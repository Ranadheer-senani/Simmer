use std::collections::{HashMap, HashSet};
use std::time::Instant;

use crate::api_types::*;
use crate::domain::{Origin, Recipe};
use crate::generator::{generate, prefs_from, DietMode, Prefs};
use crate::recommend::{self, cf_pick, cf_rank};
use crate::store::Store;

struct Split {
    user_idx: usize,
    train: HashSet<String>,
    test: HashSet<String>,
}

fn build_splits(store: &Store) -> Vec<Split> {
    let mut out = Vec::new();
    for (idx, user) in store.users.iter().enumerate() {
        if user.liked.len() < 5 {
            continue;
        }
        let mut train = HashSet::new();
        let mut test = HashSet::new();
        for (i, id) in user.liked.iter().enumerate() {
            if i % 5 == 4 {
                test.insert(id.clone());
            } else {
                train.insert(id.clone());
            }
        }
        if test.is_empty() || train.is_empty() {
            continue;
        }
        out.push(Split {
            user_idx: idx,
            train,
            test,
        });
    }
    out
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

fn popular_ids(store: &Store, seen: &HashSet<String>, limit: usize) -> Vec<String> {
    let pop = popularity(store);
    let mut ranked: Vec<(&Recipe, usize)> = store
        .recipes
        .iter()
        .filter(|r| !seen.contains(&r.id))
        .map(|r| (r, *pop.get(&r.id).unwrap_or(&0)))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    ranked.into_iter().take(limit).map(|(r, _)| r.id.clone()).collect()
}

fn neighbor_lists(vectors: &[Vec<f32>]) -> Vec<Vec<(usize, f32)>> {
    let mut out = Vec::with_capacity(vectors.len());
    for i in 0..vectors.len() {
        let mut sims = recommend::sims_from(vectors, i);
        sims.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        out.push(sims);
    }
    out
}

fn cf_recommendations(
    store: &Store,
    splits: &[Split],
    neighbors: &[Vec<(usize, f32)>],
    mode: &str,
    threshold: f32,
    page: usize,
) -> Vec<Vec<String>> {
    let mut out = Vec::with_capacity(splits.len());
    for split in splits {
        let sims = &neighbors[split.user_idx];
        let eligible: Vec<(usize, f32)> = match mode {
            "cf" => sims.iter().copied().filter(|(_, s)| *s > 0.01).take(5).collect(),
            _ => sims
                .iter()
                .copied()
                .filter(|(_, s)| *s >= threshold)
                .take(40)
                .collect(),
        };
        let seen_refs: HashSet<&str> = split.train.iter().map(|s| s.as_str()).collect();
        let mut ids: Vec<String> = cf_rank(store, &eligible, &seen_refs, page)
            .into_iter()
            .map(|p| store.recipes[p.recipe_idx].id.clone())
            .collect();
        if mode == "cf" && ids.len() < page {
            let taken: HashSet<String> = ids.iter().cloned().collect();
            let mut seen_plus = split.train.clone();
            seen_plus.extend(taken);
            ids.extend(popular_ids(store, &seen_plus, page - ids.len()));
        }
        out.push(ids);
    }
    out
}

struct RetrievalAccumulator {
    hits: usize,
    precision: f32,
    recall: f32,
    ndcg: f32,
    hit_rate: f32,
    count: usize,
    coverage: HashSet<String>,
}

fn ndcg_at(recommended: &[String], test: &HashSet<String>, page: usize) -> (usize, f32) {
    let mut hits = 0usize;
    let mut dcg = 0.0f32;
    for (rank, id) in recommended.iter().take(page).enumerate() {
        if test.contains(id) {
            hits += 1;
            dcg += 1.0 / ((rank as f32 + 2.0).log2());
        }
    }
    let ideal_hits = test.len().min(page);
    let idcg: f32 = (0..ideal_hits)
        .map(|i| 1.0 / ((i as f32 + 2.0).log2()))
        .sum();
    let ndcg = if idcg > 0.0 { dcg / idcg } else { 0.0 };
    (hits, ndcg)
}

fn accumulate(
    acc: &mut RetrievalAccumulator,
    recommended: &[String],
    test: &HashSet<String>,
    page: usize,
) {
    let (hits, ndcg) = ndcg_at(recommended, test, page);
    acc.hits += hits;
    acc.precision += hits as f32 / page as f32;
    acc.recall += hits as f32 / test.len().max(1) as f32;
    acc.ndcg += ndcg;
    acc.hit_rate += if hits > 0 { 1.0 } else { 0.0 };
    acc.count += 1;
    for id in recommended.iter().take(page) {
        if !id.starts_with("gen-") && !id.starts_with("eval-") {
            acc.coverage.insert(id.clone());
        }
    }
}

fn diet_valid(recipe: &Recipe, prefs: &Prefs) -> bool {
    let has = |t: &str| recipe.tags.iter().any(|x| x == t);
    let diet_ok = match prefs.diet {
        DietMode::Omnivore => true,
        DietMode::Pescatarian => has("vegan") || has("vegetarian") || has("pescatarian"),
        DietMode::Vegetarian => has("vegan") || has("vegetarian"),
        DietMode::Vegan => has("vegan"),
    };
    diet_ok
        && (!prefs.gluten_free || has("gluten-free"))
        && (!prefs.dairy_free || has("dairy-free"))
        && (!prefs.low_carb || has("low-carb"))
        && (!prefs.high_protein || has("high-protein"))
        && (!prefs.quick || recipe.time_min <= 25)
        && (!prefs.project || recipe.time_min >= 40)
}

fn tag_set(recipe: &Recipe) -> HashSet<&str> {
    recipe.tags.iter().map(|t| t.as_str()).collect()
}

fn jaccard_sets(a: &HashSet<&str>, b: &HashSet<&str>) -> f32 {
    if a.is_empty() && b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count() as f32;
    let union = a.union(b).count() as f32;
    inter / union.max(1.0)
}

fn quality_for(
    store: &Store,
    split: &Split,
    neighbors: &[Vec<(usize, f32)>],
    mode: &str,
    threshold: f32,
) -> (f32, f32, f32, f32, f32) {
    let user = &store.users[split.user_idx];
    let prefs = prefs_from(&store.profile(split.user_idx));
    let interest_set: HashSet<&str> = user.interests.iter().map(|i| i.tag.as_str()).collect();
    let sims = &neighbors[split.user_idx];
    let mut items: Vec<Recipe> = Vec::new();

    match mode {
        "cf" => {
            let eligible: Vec<(usize, f32)> = sims.iter().copied().filter(|(_, s)| *s > 0.01).take(5).collect();
            let seen_refs: HashSet<&str> = split.train.iter().map(|s| s.as_str()).collect();
            items = cf_pick(store, &eligible, &seen_refs, 5)
                .into_iter()
                .map(|p| store.recipes[p.recipe_idx].clone())
                .collect();
            if items.len() < 5 {
                let taken: HashSet<String> = items.iter().map(|r| r.id.clone()).collect();
                let mut seen_plus = split.train.clone();
                seen_plus.extend(taken);
                for id in popular_ids(store, &seen_plus, 5 - items.len()) {
                    if let Some(r) = store.recipe_by_id(&id) {
                        items.push(r.clone());
                    }
                }
            }
        }
        _ => {
            let qualified: Vec<(usize, f32)> = sims
                .iter()
                .copied()
                .filter(|(_, s)| *s >= threshold)
                .take(40)
                .collect();
            if mode == "hybrid" && !qualified.is_empty() {
                let seen_refs: HashSet<&str> = split.train.iter().map(|s| s.as_str()).collect();
                items = cf_pick(store, &qualified, &seen_refs, 5)
                    .into_iter()
                    .map(|p| store.recipes[p.recipe_idx].clone())
                    .collect();
            }
            let profile = store.profile(split.user_idx);
            let mut i = 0usize;
            while items.len() < 5 {
                let id = format!("eval-{}-{}-{}", mode, split.user_idx, i);
                items.push(generate(
                    &profile,
                    &user.id,
                    &id,
                    0xE7A1 + split.user_idx as u64 * 131 + i as u64,
                    Origin::Generated,
                ));
                i += 1;
            }
        }
    }

    let n = items.len().max(1);
    let valid = items.iter().filter(|r| diet_valid(r, &prefs)).count() as f32 / n as f32;
    let relevance = items
        .iter()
        .map(|r| jaccard_sets(&tag_set(r), &interest_set))
        .sum::<f32>()
        / n as f32;

    let mut div_sum = 0.0f32;
    let mut pairs = 0usize;
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            div_sum += jaccard_sets(&tag_set(&items[i]), &tag_set(&items[j]));
            pairs += 1;
        }
    }
    let diversity = if pairs > 0 {
        1.0 - div_sum / pairs as f32
    } else {
        0.0
    };
    let mut sigs: HashSet<String> = HashSet::new();
    for r in &items {
        sigs.insert(r.signature());
    }
    let duplicates = 1.0 - sigs.len() as f32 / n as f32;
    let avg_tags = items.iter().map(|r| r.tags.len() as f32).sum::<f32>() / n as f32;
    (valid, relevance, diversity, duplicates, avg_tags)
}

pub fn run(store: &Store, threshold: f32, page_size: usize) -> EvalReport {
    let started = Instant::now();
    let page = page_size.max(4);
    let vectors = recommend::all_vectors(store);
    let neighbors = neighbor_lists(&vectors);
    let splits = build_splits(store);

    let mut retrieval_reports: Vec<RetrievalMetrics> = Vec::new();
    for mode in ["cf", "hybrid", "gen"] {
        let recs = if mode == "gen" {
            vec![Vec::<String>::new(); splits.len()]
        } else {
            cf_recommendations(store, &splits, &neighbors, mode, threshold, page)
        };
        let mut acc = RetrievalAccumulator {
            hits: 0,
            precision: 0.0,
            recall: 0.0,
            ndcg: 0.0,
            hit_rate: 0.0,
            count: 0,
            coverage: HashSet::new(),
        };
        for (i, split) in splits.iter().enumerate() {
            accumulate(&mut acc, &recs[i], &split.test, page);
        }
        let count = acc.count.max(1) as f32;
        retrieval_reports.push(RetrievalMetrics {
            mode: mode.to_string(),
            precision: acc.precision / count,
            recall: acc.recall / count,
            ndcg: acc.ndcg / count,
            hit_rate: acc.hit_rate / count,
            coverage: acc.coverage.len() as f32 / store.recipes.len().max(1) as f32,
        });
    }

    let mut generation_reports: Vec<GenQuality> = Vec::new();
    for mode in ["cf", "hybrid", "gengen"] {
        let label = if mode == "gengen" { "gen" } else { mode };
        let sample: Vec<&Split> = splits.iter().take(80).collect();
        let mut validity = 0.0;
        let mut relevance = 0.0;
        let mut diversity = 0.0;
        let mut duplicates = 0.0;
        let mut avg_tags = 0.0;
        for split in &sample {
            let (v, r, d, dup, tags) = quality_for(store, split, &neighbors, label, threshold);
            validity += v;
            relevance += r;
            diversity += d;
            duplicates += dup;
            avg_tags += tags;
        }
        let count = sample.len().max(1) as f32;
        generation_reports.push(GenQuality {
            mode: label.to_string(),
            validity: validity / count,
            relevance: relevance / count,
            diversity: diversity / count,
            duplicates: duplicates / count,
            avg_tags: avg_tags / count,
        });
    }

    let mut sweep: Vec<SweepPoint> = Vec::new();
    for step in 1..=9 {
        let x = step as f32 / 10.0;
        let mut fallback = 0usize;
        let mut ndcg_sum = 0.0f32;
        let mut coverage: HashSet<String> = HashSet::new();
        let mut n = 0usize;
        for split in &splits {
            let sims = &neighbors[split.user_idx];
            let best = sims.iter().map(|(_, s)| *s).fold(0.0f32, f32::max);
            if best < x {
                // Hybrid falls back to generation here, which cannot recover a
                // held-out like, so the retrieval score for this user is zero.
                fallback += 1;
                n += 1;
                continue;
            }
            let eligible: Vec<(usize, f32)> = sims
                .iter()
                .copied()
                .filter(|(_, s)| *s >= x)
                .take(40)
                .collect();
            let seen_refs: HashSet<&str> = split.train.iter().map(|s| s.as_str()).collect();
            let ids: Vec<String> = cf_rank(store, &eligible, &seen_refs, page)
                .into_iter()
                .map(|p| store.recipes[p.recipe_idx].id.clone())
                .collect();
            let (_, ndcg) = ndcg_at(&ids, &split.test, page);
            ndcg_sum += ndcg;
            for id in &ids {
                coverage.insert(id.clone());
            }
            n += 1;
        }
        let nf = n.max(1) as f32;
        sweep.push(SweepPoint {
            threshold: x,
            fallback_rate: fallback as f32 / nf,
            ndcg: ndcg_sum / nf,
            coverage: coverage.len() as f32 / store.recipes.len().max(1) as f32,
        });
    }

    let user_count = splits.len();
    let holdout: usize = splits.iter().map(|s| s.test.len()).sum();

    EvalReport {
        users: user_count,
        holdout_likes: holdout,
        page_size: page,
        threshold,
        retrieval: retrieval_reports,
        generation: generation_reports,
        sweep,
        notes: vec![
            "Each user's liked items are split 80/20. The 20% hold-out is never used to build the feed.".to_string(),
            "Generated recipes are new items, so they cannot match a held-out like. Retrieval metrics therefore measure the collaborative path; generation quality is scored separately.".to_string(),
            "Hybrid NDCG drops as the threshold rises because more users fall back to generation, which has no ground truth to retrieve.".to_string(),
            "Diet validity checks whether each card carries the requested diet tags (vegan, gluten-free, low-carb, …) and fits the requested time budget.".to_string(),
        ],
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_runs_and_has_expected_shape() {
        let store = Store::seed();
        let report = run(&store, 0.4, 10);
        assert!(report.users > 100);
        assert_eq!(report.retrieval.len(), 3);
        assert_eq!(report.generation.len(), 3);
        assert_eq!(report.sweep.len(), 9);
        let hybrid = report.retrieval.iter().find(|r| r.mode == "hybrid").unwrap();
        assert!(hybrid.ndcg >= 0.0);
    }
}
