use std::collections::{HashMap, HashSet};
use std::time::Instant;

use crate::api_types::*;
use crate::domain::{Interest, Origin, Recipe, User};
use crate::filters::{Filters, Relaxation};
use crate::generator;
use crate::store::Store;

/// The feed never returns fewer than this many cards when a filter set is
/// mathematically unsatisfiable. Extra cards are clearly labelled near matches.
const MIN_RESULTS: usize = 3;

pub fn all_vectors(store: &Store) -> Vec<Vec<f32>> {
    let dim = store.tags.len();
    store
        .users
        .iter()
        .map(|u| {
            let mut v = vec![0.0f32; dim];
            for interest in &u.interests {
                if let Some(&idx) = store.tag_index.get(&interest.tag) {
                    let idf = store.idf.get(idx).copied().unwrap_or(1.0);
                    v[idx] = interest.weight * idf;
                }
            }
            v
        })
        .collect()
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for i in 0..a.len().min(b.len()) {
        dot += a[i] * b[i];
        na += a[i] * a[i];
        nb += b[i] * b[i];
    }
    if na <= 0.0 || nb <= 0.0 {
        0.0
    } else {
        (dot / (na.sqrt() * nb.sqrt())).clamp(0.0, 1.0)
    }
}

pub fn sims_from(vectors: &[Vec<f32>], idx: usize) -> Vec<(usize, f32)> {
    let mut out = Vec::with_capacity(vectors.len().saturating_sub(1));
    for j in 0..vectors.len() {
        if j == idx {
            continue;
        }
        out.push((j, cosine(&vectors[idx], &vectors[j])));
    }
    out
}

pub fn histogram(sims: &[(usize, f32)]) -> Vec<HistBucket> {
    let mut counts = [0u32; 10];
    for (_, s) in sims {
        let bucket = ((*s * 10.0).floor() as usize).min(9);
        counts[bucket] += 1;
    }
    (0..10)
        .map(|i| HistBucket {
            label: format!("{}–{}%", i * 10, (i + 1) * 10),
            count: counts[i],
        })
        .collect()
}

fn shared_tags(store: &Store, a: usize, b: usize, limit: usize) -> Vec<String> {
    let ua = &store.users[a];
    let ub = &store.users[b];
    let mut shared: Vec<(f32, String)> = Vec::new();
    for ia in &ua.interests {
        if ia.weight < 0.15 {
            continue;
        }
        if let Some(ib) = ub.interests.iter().find(|i| i.tag == ia.tag) {
            if ib.weight < 0.15 {
                continue;
            }
            let idf = store
                .tag_index
                .get(&ia.tag)
                .and_then(|i| store.idf.get(*i))
                .copied()
                .unwrap_or(1.0);
            shared.push((ia.weight * ib.weight * idf, store.tag_label(&ia.tag)));
        }
    }
    shared.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    shared.into_iter().take(limit).map(|(_, t)| t).collect()
}

pub fn neighbor_infos(
    store: &Store,
    idx: usize,
    sims: &[(usize, f32)],
    threshold: f32,
    qualified_only: bool,
) -> Vec<NeighborInfo> {
    sims.iter()
        .filter(|(_, s)| !qualified_only || *s >= threshold)
        .take(8)
        .map(|(uid, sim)| NeighborInfo {
            id: store.users[*uid].id.clone(),
            name: store.users[*uid].name.clone(),
            sim: *sim,
            shared: shared_tags(store, idx, *uid, 4),
        })
        .collect()
}

fn popularity(store: &Store) -> HashMap<String, usize> {
    let mut map: HashMap<String, usize> = HashMap::new();
    for u in &store.users {
        for id in &u.liked {
            *map.entry(id.clone()).or_insert(0) += 1;
        }
    }
    map
}

fn jaccard(a: &HashSet<&str>, b: &HashSet<&str>) -> f32 {
    if a.is_empty() && b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count() as f32;
    let union = a.union(b).count() as f32;
    inter / union.max(1.0)
}

#[derive(Clone)]
pub struct Picked {
    pub recipe_idx: usize,
    pub score: f32,
    pub sources: Vec<(usize, f32)>,
}

fn cf_candidates(
    store: &Store,
    neighbors: &[(usize, f32)],
    seen: &HashSet<&str>,
    filters: &Filters,
    pool: usize,
) -> Vec<Picked> {
    let index = store.recipe_index();
    let pop = popularity(store);
    let mut scores: HashMap<usize, (f32, Vec<(usize, f32)>)> = HashMap::new();
    for (neighbor_id, sim) in neighbors.iter().take(40) {
        let neighbor = &store.users[*neighbor_id];
        for item_id in &neighbor.liked {
            if seen.contains(item_id.as_str()) {
                continue;
            }
            if let Some(&recipe_idx) = index.get(item_id.as_str()) {
                if !filters.matches(&store.recipes[recipe_idx]) {
                    continue;
                }
                let p = *pop.get(item_id.as_str()).unwrap_or(&0) as f32;
                let entry = scores.entry(recipe_idx).or_insert((0.0, Vec::new()));
                entry.0 += sim.powi(2) * (1.0 + 0.06 * (1.0 + p).ln());
                if !entry.1.iter().any(|(id, _)| id == neighbor_id) {
                    entry.1.push((*neighbor_id, *sim));
                }
            }
        }
    }

    let mut candidates: Vec<Picked> = scores
        .into_iter()
        .map(|(recipe_idx, (score, mut sources))| {
            sources.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            sources.truncate(3);
            Picked {
                recipe_idx,
                score,
                sources,
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    candidates.truncate(pool);
    candidates
}

/// Plain score-ordered ranking, used by the offline evaluator where MMR would
/// only blur the retrieval signal.
pub fn cf_rank(store: &Store, neighbors: &[(usize, f32)], seen: &HashSet<&str>, limit: usize) -> Vec<Picked> {
    let mut ranked = cf_candidates(store, neighbors, seen, &Filters::default(), 120);
    ranked.truncate(limit);
    ranked
}

/// Maximal marginal relevance re-ranking for the live feed.
pub fn cf_pick(store: &Store, neighbors: &[(usize, f32)], seen: &HashSet<&str>, limit: usize) -> Vec<Picked> {
    cf_pick_filtered(store, neighbors, seen, &Filters::default(), limit)
}

pub fn cf_pick_filtered(
    store: &Store,
    neighbors: &[(usize, f32)],
    seen: &HashSet<&str>,
    filters: &Filters,
    limit: usize,
) -> Vec<Picked> {
    let candidates = cf_candidates(store, neighbors, seen, filters, 80);
    if candidates.is_empty() {
        return candidates;
    }
    let sets: Vec<HashSet<&str>> = candidates
        .iter()
        .map(|c| {
            store.recipes[c.recipe_idx]
                .tags
                .iter()
                .map(|t| t.as_str())
                .collect()
        })
        .collect();
    let max_score = candidates[0].score.max(1e-6);
    let mut remaining: Vec<usize> = (0..candidates.len()).collect();
    let mut selected: Vec<usize> = Vec::new();
    while selected.len() < limit && !remaining.is_empty() {
        let mut best_pos = 0usize;
        let mut best_val = f32::NEG_INFINITY;
        for (pos, &ci) in remaining.iter().enumerate() {
            let relevance = candidates[ci].score / max_score;
            let redundancy = selected
                .iter()
                .map(|&si| jaccard(&sets[si], &sets[ci]))
                .fold(0.0f32, f32::max);
            let value = 0.72 * relevance - 0.28 * redundancy;
            if value > best_val {
                best_val = value;
                best_pos = pos;
            }
        }
        let ci = remaining.remove(best_pos);
        selected.push(ci);
    }
    selected.into_iter().map(|i| candidates[i].clone()).collect()
}

fn source_users(store: &Store, sources: &[(usize, f32)]) -> Vec<SourceUser> {
    sources
        .iter()
        .take(3)
        .map(|(id, sim)| SourceUser {
            id: store.users[*id].id.clone(),
            name: store.users[*id].name.clone(),
            sim: *sim,
        })
        .collect()
}

fn pct(v: f32) -> i32 {
    (v * 100.0).round() as i32
}

fn cf_reason(store: &Store, sources: &[(usize, f32)]) -> CardReason {
    if sources.is_empty() {
        return CardReason {
            kind: "popular".to_string(),
            text: "Popular across the community right now.".to_string(),
        };
    }
    let first = &store.users[sources[0].0];
    if sources.len() == 1 {
        CardReason {
            kind: "collaborative".to_string(),
            text: format!(
                "Liked by {} · {}% interest match",
                first.name,
                pct(sources[0].1)
            ),
        }
    } else {
        let min = sources.iter().map(|(_, s)| *s).fold(f32::INFINITY, f32::min);
        let max = sources.iter().map(|(_, s)| *s).fold(0.0, f32::max);
        CardReason {
            kind: "collaborative".to_string(),
            text: format!(
                "Liked by {} +{} neighbor{} · {}–{}% match",
                first.name,
                sources.len() - 1,
                if sources.len() > 2 { "s" } else { "" },
                pct(min),
                pct(max)
            ),
        }
    }
}

fn generated_reason(
    store: &Store,
    user_idx: usize,
    threshold: f32,
    qualified_empty: bool,
    synthesis_sources: &[(usize, f32)],
) -> CardReason {
    if !synthesis_sources.is_empty() {
        let names: Vec<String> = synthesis_sources
            .iter()
            .take(2)
            .map(|(id, _)| store.users[*id].name.clone())
            .collect();
        return CardReason {
            kind: "synthesis".to_string(),
            text: format!(
                "Synthesized from your interests + {}",
                names.join(" & ")
            ),
        };
    }
    let labels = store.top_interest_labels(user_idx, 3);
    let joined = if labels.is_empty() {
        "your saved tastes".to_string()
    } else {
        labels.join(", ")
    };
    if qualified_empty {
        CardReason {
            kind: "generated".to_string(),
            text: format!(
                "No neighbor above your {}% threshold — generated from {}.",
                pct(threshold),
                joined
            ),
        }
    } else {
        CardReason {
            kind: "generated".to_string(),
            text: format!("Generated from {}.", joined),
        }
    }
}

fn relaxed_reason(relaxation: &Relaxation) -> CardReason {
    let dropped = if relaxation.dropped.is_empty() {
        "the active filters".to_string()
    } else {
        relaxation.dropped.join(", ")
    };
    CardReason {
        kind: "relaxed".to_string(),
        text: format!("Near match — relaxes {}.", dropped),
    }
}

fn make_cf_card(store: &Store, user_idx: usize, picked: Picked) -> FeedCard {
    let user = &store.users[user_idx];
    let recipe = store.recipes[picked.recipe_idx].clone();
    let liked = user.liked.iter().any(|id| id == &recipe.id);
    let reason = cf_reason(store, &picked.sources);
    FeedCard {
        recipe,
        reason,
        score: picked.score,
        sources: source_users(store, &picked.sources),
        liked,
    }
}

fn existing_signatures(store: &Store) -> HashSet<String> {
    store.recipes.iter().map(|r| r.signature()).collect()
}

fn trace_items() -> bool {
    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TRACE.get_or_init(|| {
        std::env::var("SIMMER_TRACE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

/// Short deterministic tag for a filter set. Generated IDs include it so the
/// same `(user, seed)` under different filters cannot reuse an unfiltered card.
fn filter_tag(filters: &Filters) -> String {
    let parts = filters.describe();
    if parts.is_empty() {
        return "base".to_string();
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in parts.join("|").bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:08x}", (hash ^ (hash >> 32)) as u32)
}

fn store_generated(store: &mut Store, recipe: Recipe) {
    if let Some(pos) = store.recipes.iter().position(|r| r.id == recipe.id) {
        store.recipes[pos] = recipe;
    } else {
        store.recipes.push(recipe);
    }
}

fn generate_into(
    store: &mut Store,
    profile: &HashMap<String, f32>,
    user_id: &str,
    batch_seed: u64,
    index: usize,
    filters: &Filters,
    sigs: &mut HashSet<String>,
) -> Option<Recipe> {
    let id = format!(
        "gen-{}-{}-{}-{}",
        user_id,
        batch_seed,
        filter_tag(filters),
        index
    );
    if let Some(existing) = store.recipe_by_id(&id) {
        if filters.matches(existing) {
            if trace_items() {
                eprintln!("[generate] {} reused (already in corpus)", id);
            }
            return Some(existing.clone());
        }
    }
    let started = Instant::now();
    // `generate_with` tries to satisfy the filters, but diet/dish constraints
    // can still produce a miss; retry with different seeds.
    for attempt in 0..64u64 {
        let seed = batch_seed
            ^ (index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ attempt.wrapping_mul(0xD1B5_4A32_D192_ED03);
        let recipe =
            generator::generate_with(profile, user_id, &id, seed, Origin::Generated, filters);
        let sig = recipe.signature();
        if !sigs.contains(&sig) && filters.matches(&recipe) {
            sigs.insert(sig);
            store_generated(store, recipe.clone());
            if trace_items() {
                eprintln!(
                    "[generate] {} \"{}\" in {:.3} ms (attempt {})",
                    id,
                    recipe.title,
                    started.elapsed().as_secs_f64() * 1000.0,
                    attempt + 1
                );
            }
            return Some(recipe);
        }
    }
    // Filters win over page size: an empty slot is better than a card that
    // contradicts the active diet, time or macro constraints.
    if trace_items() {
        eprintln!(
            "[generate] {} no recipe satisfied the active filters after 64 attempts; leaving the slot empty",
            id
        );
    }
    None
}

fn generate_synthesis(
    store: &mut Store,
    user_idx: usize,
    neighbors: &[(usize, f32)],
    seed: u64,
    filters: &Filters,
    sigs: &mut HashSet<String>,
) -> Option<Recipe> {
    let user_id = store.users[user_idx].id.clone();
    let id = format!("syn-{}-{}-{}", user_id, seed, filter_tag(filters));
    if let Some(existing) = store.recipe_by_id(&id) {
        if filters.matches(existing) {
            return Some(existing.clone());
        }
    }
    let mut profile = store.profile(user_idx);
    for value in profile.values_mut() {
        *value *= 0.65;
    }
    for (neighbor_idx, sim) in neighbors.iter().take(2) {
        for interest in &store.users[*neighbor_idx].interests {
            let entry = profile.entry(interest.tag.clone()).or_insert(0.0);
            *entry = (*entry + interest.weight * 0.4 * sim).min(1.0);
        }
    }
    let started = Instant::now();
    let recipe = generator::generate_with(&profile, &user_id, &id, seed, Origin::Generated, filters);
    if sigs.contains(&recipe.signature()) || !filters.matches(&recipe) {
        return None;
    }
    sigs.insert(recipe.signature());
    store_generated(store, recipe.clone());
    if trace_items() {
        eprintln!(
            "[generate] {} \"{}\" in {:.3} ms (synthesis: profile + {} neighbor{})",
            id,
            recipe.title,
            started.elapsed().as_secs_f64() * 1000.0,
            neighbors.len().min(2),
            if neighbors.len().min(2) == 1 { "" } else { "s" }
        );
    }
    Some(recipe)
}

fn popular_pick(store: &Store, seen: &HashSet<&str>, filters: &Filters, limit: usize) -> Vec<usize> {
    let pop = popularity(store);
    let mut ranked: Vec<(&Recipe, usize)> = store
        .recipes
        .iter()
        // Generated recipes are private until somebody saves them. Seeds and
        // uploads are already public, so they fall back to community popularity.
        .filter(|r| {
            !seen.contains(r.id.as_str())
                && filters.matches(r)
                && (r.origin != Origin::Generated
                    || pop.get(r.id.as_str()).copied().unwrap_or(0) > 0)
        })
        .map(|r| (r, *pop.get(&r.id).unwrap_or(&0)))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    ranked.into_iter().take(limit).map(|(r, _)| {
        store.recipes.iter().position(|x| x.id == r.id).unwrap_or(0)
    }).collect()
}

pub fn feed(store: &mut Store, user_idx: usize, opts: &FeedOptions) -> FeedResponse {
    let started = Instant::now();
    let vectors = all_vectors(store);
    let mut sims = sims_from(&vectors, user_idx);
    sims.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let best_sim = sims.first().map(|(_, s)| *s).unwrap_or(0.0);
    let qualified: Vec<(usize, f32)> = sims
        .iter()
        .copied()
        .filter(|(_, s)| *s >= opts.threshold)
        .collect();

    let user_id = store.users[user_idx].id.clone();
    let profile = store.profile(user_idx);
    let seen_ids: Vec<String> = store.users[user_idx].liked.clone();
    let seen: HashSet<&str> = seen_ids.iter().map(|s| s.as_str()).collect();

    let mut cards: Vec<FeedCard> = Vec::new();
    let mut gen_ms = 0.0;
    let mut branch = "generative".to_string();
    let mut sigs: Option<HashSet<String>> = None;
    let mut gen_index = 0usize;

    let qualified_empty = qualified.is_empty();

    match opts.mode {
        FeedMode::Collaborative => {
            let neighbors: Vec<(usize, f32)> = sims
                .iter()
                .copied()
                .filter(|(_, s)| *s > 0.01)
                .take(5)
                .collect();
            let picked = cf_pick_filtered(store, &neighbors, &seen, &opts.filters, opts.page_size);
            cards = picked
                .into_iter()
                .map(|p| make_cf_card(store, user_idx, p))
                .collect();
            branch = "collaborative".to_string();
            if cards.len() < opts.page_size {
                for recipe_idx in
                    popular_pick(store, &seen, &opts.filters, opts.page_size - cards.len())
                {
                    let recipe = store.recipes[recipe_idx].clone();
                    let liked = store.users[user_idx].liked.iter().any(|id| id == &recipe.id);
                    cards.push(FeedCard {
                        recipe,
                        reason: CardReason {
                            kind: "popular".to_string(),
                            text: "Popular across the community right now.".to_string(),
                        },
                        score: 0.0,
                        sources: Vec::new(),
                        liked,
                    });
                }
            }
        }
        FeedMode::Generative => {
            branch = "generative".to_string();
        }
        FeedMode::Hybrid => {
            if !qualified_empty {
                let picked =
                    cf_pick_filtered(store, &qualified, &seen, &opts.filters, opts.page_size);
                cards = picked
                    .into_iter()
                    .map(|p| make_cf_card(store, user_idx, p))
                    .collect();
                branch = if cards.is_empty() {
                    "generative".to_string()
                } else if cards.len() >= opts.page_size {
                    "collaborative".to_string()
                } else {
                    "mixed".to_string()
                };
            }
        }
    }

    let needs_generation = cards.len() < opts.page_size;
    if needs_generation {
        let gen_start = Instant::now();
        if sigs.is_none() {
            sigs = Some(existing_signatures(store));
        }
        let mut sig_set = sigs.take().unwrap();

        if opts.mode == FeedMode::Hybrid
            && opts.synthesis
            && qualified.len() >= 2
            && cards.len() + 1 < opts.page_size
        {
            if let Some(recipe) = generate_synthesis(
                store,
                user_idx,
                &qualified,
                opts.seed ^ 0x5EED_5EED,
                &opts.filters,
                &mut sig_set,
            ) {
                let reason = generated_reason(store, user_idx, opts.threshold, qualified_empty, &qualified);
                cards.push(FeedCard {
                    recipe,
                    reason,
                    score: 0.0,
                    sources: source_users(store, &qualified),
                    liked: false,
                });
            }
        }

        // If the active filters are unsatisfiable for this profile, generation
        // leaves slots empty rather than returning cards that break them.
        let mut empty_attempts = 0usize;
        while cards.len() < opts.page_size && empty_attempts < 3 {
            let Some(recipe) = generate_into(
                store,
                &profile,
                &user_id,
                opts.seed,
                gen_index,
                &opts.filters,
                &mut sig_set,
            ) else {
                gen_index += 1;
                empty_attempts += 1;
                continue;
            };
            gen_index += 1;
            empty_attempts = 0;
            let reason =
                generated_reason(store, user_idx, opts.threshold, qualified_empty, &[]);
            cards.push(FeedCard {
                recipe,
                reason,
                score: 0.0,
                sources: Vec::new(),
                liked: false,
            });
        }
        gen_ms = gen_start.elapsed().as_secs_f64() * 1000.0;
    }

    // Minimum-results safety net. Exact filters stay strict: if they cannot
    // fill three cards, we borrow real recipes under progressively looser
    // filter sets (then generate if necessary) and label every extra card as a
    // near match. Diet is relaxed last.
    let mut relaxed_labels: Vec<String> = Vec::new();
    if opts.filters.active_count() > 0 && cards.len() < MIN_RESULTS {
        let target = MIN_RESULTS.min(opts.page_size).max(cards.len());
        let fallback_started = Instant::now();
        for stage in opts.filters.relaxations() {
            if cards.len() >= target {
                break;
            }
            let before = cards.len();

            let mut blocked: HashSet<String> =
                seen.iter().map(|id| id.to_string()).collect();
            for card in &cards {
                blocked.insert(card.recipe.id.clone());
            }
            let blocked_refs: HashSet<&str> = blocked.iter().map(String::as_str).collect();
            for recipe_idx in
                popular_pick(store, &blocked_refs, &stage.filters, target - cards.len())
            {
                let recipe = store.recipes[recipe_idx].clone();
                let liked = store.users[user_idx].liked.iter().any(|id| id == &recipe.id);
                cards.push(FeedCard {
                    recipe,
                    reason: relaxed_reason(&stage),
                    score: 0.0,
                    sources: Vec::new(),
                    liked,
                });
            }

            if cards.len() < target {
                if sigs.is_none() {
                    sigs = Some(existing_signatures(store));
                }
                let mut sig_set = sigs.take().unwrap();
                let mut empty_attempts = 0usize;
                while cards.len() < target && empty_attempts < 3 {
                    let Some(recipe) = generate_into(
                        store,
                        &profile,
                        &user_id,
                        opts.seed,
                        gen_index,
                        &stage.filters,
                        &mut sig_set,
                    ) else {
                        gen_index += 1;
                        empty_attempts += 1;
                        continue;
                    };
                    gen_index += 1;
                    empty_attempts = 0;
                    cards.push(FeedCard {
                        recipe,
                        reason: relaxed_reason(&stage),
                        score: 0.0,
                        sources: Vec::new(),
                        liked: false,
                    });
                }
                sigs = Some(sig_set);
            }

            if cards.len() > before {
                for label in &stage.dropped {
                    if !relaxed_labels.contains(label) {
                        relaxed_labels.push(label.clone());
                    }
                }
            }
        }
        gen_ms += fallback_started.elapsed().as_secs_f64() * 1000.0;
    }

    let relaxed_count = cards
        .iter()
        .filter(|card| card.reason.kind == "relaxed")
        .count();
    let exact_count = cards.len().saturating_sub(relaxed_count);
    let generated_count = cards
        .iter()
        .filter(|card| card.recipe.origin == Origin::Generated)
        .count();
    let total_ms = started.elapsed().as_secs_f64() * 1000.0;

    let base_note = match (branch.as_str(), qualified_empty) {
        ("generative", true) => format!(
            "No user shares enough of your interests to clear the {}% threshold, so the feed was generated from your profile.",
            pct(opts.threshold)
        ),
        ("generative", false) => "Generation mode: every card was composed from your interests.".to_string(),
        ("mixed", _) => format!(
            "{} neighbor(s) cleared the threshold; generated cards fill the rest of the page.",
            qualified.len()
        ),
        ("collaborative", _) => format!(
            "{} neighbor(s) cleared the threshold; the feed is ranked from their likes and diversified with MMR.",
            qualified.len()
        ),
        _ => "Feed assembled from the collaborative and generative paths.".to_string(),
    };

    let note = if relaxed_count > 0 {
        let dropped = if relaxed_labels.is_empty() {
            "some constraints".to_string()
        } else {
            relaxed_labels.join(", ")
        };
        let filters = opts.filters.describe().join(", ");
        if exact_count == 0 {
            format!(
                "No exact recipe met all filters ({filters}). Showing {relaxed_count} near match{} that relax{} {dropped} — each card is labelled.",
                if relaxed_count == 1 { "" } else { "es" },
                if relaxed_count == 1 { "es" } else { "" },
            )
        } else {
            format!(
                "Only {exact_count} exact recipe{} met all filters ({filters}); {relaxed_count} near match{} fill the minimum, relaxing {dropped}.",
                if exact_count == 1 { "" } else { "s" },
                if relaxed_count == 1 { "" } else { "es" },
            )
        }
    } else {
        base_note
    };

    let debug = FeedDebug {
        best_sim,
        threshold: opts.threshold,
        branch: branch.clone(),
        qualified_count: qualified.len(),
        qualified: neighbor_infos(store, user_idx, &sims, opts.threshold, true),
        top: neighbor_infos(store, user_idx, &sims, opts.threshold, false),
        histogram: histogram(&sims),
        generated_count,
        exact_count,
        relaxed_count,
        total_users: store.users.len(),
        gen_ms,
        total_ms,
        note,
    };

    let metrics = metrics(store, Some(user_idx), opts.threshold);

    FeedResponse {
        user: store.summary(user_idx),
        interests: store.users[user_idx].interests.clone(),
        cards,
        debug,
        metrics,
    }
}

/// The user's saved shelf, newest first. Generated cards carry their author so
/// the UI can say "composed for Nia" when someone else's recipe shows up.
pub fn saved(store: &Store, user_idx: usize) -> SavedResponse {
    let user = &store.users[user_idx];
    let mut cards = Vec::new();
    for id in user.liked.iter().rev() {
        let Some(recipe) = store.recipe_by_id(id) else {
            continue;
        };
        let author_name = store
            .users
            .iter()
            .find(|u| u.id == recipe.author)
            .map(|u| u.name.clone());
        let reason = match recipe.origin {
            Origin::Generated => {
                if recipe.author == user.id {
                    CardReason {
                        kind: "saved".to_string(),
                        text: "Composed for you".to_string(),
                    }
                } else {
                    CardReason {
                        kind: "saved".to_string(),
                        text: format!(
                            "Composed for {}",
                            author_name.unwrap_or_else(|| "another cook".to_string())
                        ),
                    }
                }
            }
            Origin::Seed => CardReason {
                kind: "saved".to_string(),
                text: "Community recipe".to_string(),
            },
            Origin::Uploaded => CardReason {
                kind: "saved".to_string(),
                text: match author_name {
                    Some(name) if recipe.author == user.id => format!("Shared by you ({name})"),
                    Some(name) => format!("Shared by {name}"),
                    None => "Shared by a Simmer cook".to_string(),
                },
            },
        };
        cards.push(FeedCard {
            recipe: recipe.clone(),
            reason,
            score: 0.0,
            sources: Vec::new(),
            liked: true,
        });
    }
    SavedResponse {
        user: store.summary(user_idx),
        cards,
    }
}

pub fn neighbors(store: &Store, user_idx: usize, threshold: f32) -> NeighborsResponse {    let vectors = all_vectors(store);
    let mut sims = sims_from(&vectors, user_idx);
    sims.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let best_sim = sims.first().map(|(_, s)| *s).unwrap_or(0.0);
    NeighborsResponse {
        best_sim,
        threshold,
        qualified: neighbor_infos(store, user_idx, &sims, threshold, true),
        top: neighbor_infos(store, user_idx, &sims, threshold, false),
        histogram: histogram(&sims),
        total_users: store.users.len(),
    }
}

pub fn metrics(store: &Store, user_idx: Option<usize>, threshold: f32) -> Metrics {
    let vectors = all_vectors(store);
    let mut fallback = 0usize;
    let mut best_sum = 0.0f32;
    for i in 0..store.users.len() {
        let best = sims_from(&vectors, i)
            .iter()
            .map(|(_, s)| *s)
            .fold(0.0f32, f32::max);
        if best < threshold {
            fallback += 1;
        }
        best_sum += best;
    }
    let user_count = store.users.len().max(1);
    let (best_sim, qualified_neighbors) = if let Some(idx) = user_idx {
        let sims = sims_from(&vectors, idx);
        let best = sims.iter().map(|(_, s)| *s).fold(0.0f32, f32::max);
        let q = sims.iter().filter(|(_, s)| *s >= threshold).count();
        (best, q)
    } else {
        (0.0, 0)
    };

    let mut distinct: HashSet<&str> = HashSet::new();
    for recipe in &store.recipes {
        for tag in &recipe.tags {
            if store.tag_index.contains_key(tag) {
                distinct.insert(tag.as_str());
            }
        }
    }
    let coverage = distinct.len() as f32 / store.tags.len().max(1) as f32;
    let generated = store
        .recipes
        .iter()
        .filter(|r| r.origin == Origin::Generated)
        .count();
    let seed_count = store.recipes.len() - generated;
    let like_count: usize = store.users.iter().map(|u| u.liked.len()).sum();

    Metrics {
        fallback_rate: fallback as f32 / user_count as f32,
        avg_best_sim: best_sum / user_count as f32,
        best_sim,
        qualified_neighbors,
        corpus_size: store.recipes.len(),
        generated_count: generated,
        seed_count,
        coverage,
        tag_count: store.tags.len(),
        user_count: store.users.len(),
        like_count,
        avg_likes: like_count as f32 / user_count as f32,
    }
}

pub fn user_interest_weights(user: &User) -> HashMap<String, f32> {
    let mut map = HashMap::new();
    for i in &user.interests {
        map.insert(i.tag.clone(), i.weight);
    }
    map
}

pub fn interest_labels(store: &Store, interests: &[Interest]) -> Vec<String> {
    interests
        .iter()
        .map(|i| store.tag_label(&i.tag))
        .collect()
}
