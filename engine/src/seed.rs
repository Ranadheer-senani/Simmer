use std::collections::HashSet;

use crate::domain::{Interest, Origin, Recipe, User};
use crate::generator::{generate, profile_map};
use crate::rng::Rng;
use crate::store::Store;
use crate::taxonomy::*;

const FIRST: &[&str] = &[
    "Maya", "Diego", "Amina", "Nia", "Elena", "Luca", "Priya", "Kenji", "Sofia", "Mateo", "Hana",
    "Omar", "Leila", "Noah", "Ines", "Kwame", "Yara", "Ravi", "Mei", "Tomas", "Anika", "Jonas",
    "Camila", "Ade", "Sana", "Felix", "Zara", "Hugo", "Aisha", "Ren",
];

const LAST: &[&str] = &[
    "Chen", "Ramírez", "Okafor", "Osei", "Rossi", "Bianchi", "Patel", "Tanaka", "Alvarez", "García",
    "Kim", "Haddad", "Nasser", "Williams", "Costa", "Mensah", "Khalil", "Iyer", "Wu", "Novak",
    "Sharma", "Berg", "Silva", "Adeyemi", "Iqbal", "Weber", "Khan", "Martin", "Diallo", "Park",
];

struct Cluster {
    tags: &'static [&'static str],
    count: usize,
    bios: &'static [&'static str],
}

const CLUSTERS: &[Cluster] = &[
    Cluster {
        tags: &["italian", "pasta", "garlic", "parmesan", "comfort", "weeknight", "tomato"],
        count: 24,
        bios: &[
            "Weeknight pasta, good olive oil, and a lot of parmesan.",
            "Cooks Italian food the way their nonna would approve of.",
            "Always testing a new ragù or a 20-minute tomato sauce.",
        ],
    },
    Cluster {
        tags: &["korean", "spicy", "gochujang", "kimchi", "quick", "sesame", "rice"],
        count: 16,
        bios: &[
            "Gochujang in the fridge at all times.",
            "Chasing the perfect crispy rice and banchan spread.",
            "Spicy, fast, and heavy on sesame.",
        ],
    },
    Cluster {
        tags: &["japanese", "salmon", "miso", "rice", "quick", "fresh", "sesame"],
        count: 14,
        bios: &[
            "Clean Japanese flavors and very good rice.",
            "Miso, salmon, scallions — the weeknight rotation.",
            "Believes a rice bowl can fix most days.",
        ],
    },
    Cluster {
        tags: &["mexican", "spicy", "blackbeans", "lime", "cilantro", "quick", "corn"],
        count: 18,
        bios: &[
            "Tacos are a food group.",
            "Lime on everything, extra cilantro, no apologies.",
            "Weeknight Mexican with a serious salsa habit.",
        ],
    },
    Cluster {
        tags: &["indian", "vegetarian", "lentils", "turmeric", "weeknight", "cilantro", "rice"],
        count: 18,
        bios: &[
            "Dal on repeat, with a rotating cast of tadkas.",
            "Vegetarian Indian cooking, mostly from memory.",
            "Turmeric, cumin, and a very full spice drawer.",
        ],
    },
    Cluster {
        tags: &["thai", "spicy", "coconut", "lime", "quick", "cilantro", "tofu"],
        count: 12,
        bios: &[
            "Coconut curry and lime leaves, always.",
            "Thai takeout energy, made at home.",
            "Balancing sweet, sour, salty, and hot.",
        ],
    },
    Cluster {
        tags: &["mediterranean", "fresh", "chickpeas", "lemon", "feta", "quinoa", "no-cook"],
        count: 16,
        bios: &[
            "Big bowls of chickpeas, herbs, and lemon.",
            "Warm-weather cooking with very little stove time.",
            "Feta is a personality trait.",
        ],
    },
    Cluster {
        tags: &["ethiopian", "berbere", "lentils", "comfort", "vegetarian", "cabbage", "one-pan"],
        count: 8,
        bios: &[
            "Berbere-spiced everything, cooked low and slow.",
            "Loves a good injera spread and misir wot.",
            "Comfort food with a deep spice cabinet.",
        ],
    },
    Cluster {
        tags: &["chinese", "tofu", "ginger", "soy", "quick", "rice", "bokchoy"],
        count: 12,
        bios: &[
            "Wok hei or bust.",
            "Fast stir-fries with ginger and scallions.",
            "Tofu, greens, rice — the eternal rotation.",
        ],
    },
    Cluster {
        tags: &["baking", "comfort", "weekend", "butter", "cinnamon", "sweet", "bread"],
        count: 12,
        bios: &[
            "Weekend baker, weekday snacker.",
            "Butter, cinnamon, and a warm oven.",
            "Will spend all Sunday on a loaf.",
        ],
    },
    Cluster {
        tags: &["high-protein", "chicken", "beef", "one-pan", "weeknight", "garlic", "broccoli"],
        count: 14,
        bios: &[
            "One pan, lots of protein, minimal cleanup.",
            "Training hard and eating accordingly.",
            "Simple savory dinners with big portions.",
        ],
    },
    Cluster {
        tags: &["gluten-free", "quick", "quinoa", "fresh", "chicken", "lemon", "spinach"],
        count: 10,
        bios: &[
            "Gluten-free and impatient.",
            "Fresh, fast meals that happen to be GF.",
            "Quinoa salads and lemon chicken on repeat.",
        ],
    },
    Cluster {
        tags: &["vietnamese", "fresh", "fishsauce", "lime", "mint", "ricenoodles", "quick"],
        count: 8,
        bios: &[
            "Herbs, lime, and fish sauce — the trio.",
            "Rice noodle salads and strong iced coffee.",
            "Always chasing a brighter, fresher bowl.",
        ],
    },
    Cluster {
        tags: &["westafrican", "peanuts", "comfort", "one-pan", "chicken", "tomato", "ginger"],
        count: 8,
        bios: &[
            "Peanut stew and rice, the ultimate comfort.",
            "Big pots, deep flavor, good company.",
            "Tomato, ginger, and chili by the handful.",
        ],
    },
];

const JITTER: &[&str] = &[
    "italian", "korean", "japanese", "mexican", "indian", "thai", "mediterranean", "ethiopian",
    "chinese", "french", "american", "westafrican", "vietnamese", "middleeastern", "peruvian",
    "nordic", "caribbean", "filipino", "garlic", "ginger", "lime", "lemon", "cilantro", "basil",
    "chickpeas", "lentils", "tofu", "salmon", "chicken", "beef", "mushroom", "eggplant",
    "coconut", "peanuts", "sesame", "tomato", "spinach", "cabbage", "comfort", "fresh", "smoky",
    "spicy", "tangy", "umami", "cozy", "quick", "weeknight", "weekend", "one-pan", "sheet-pan",
    "no-cook", "slow-cook", "baking", "meal-prep", "fermenting",
];

fn seed_recipes() -> Vec<Recipe> {
    let mut rng = Rng::new(0xC0FF_EE_2026);
    let mut recipes: Vec<Recipe> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut id_counter = 0usize;

    // Balanced cuisine coverage: walk the cuisine list in order.
    for step in 0..560 {
        let cuisine = &CUISINES[step % CUISINES.len()];
        let mut profile: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
        profile.insert(cuisine.id.to_string(), 0.9);
        for _ in 0..2 {
            let p = rng.pick(cuisine.proteins);
            profile.insert((*p).to_string(), 0.5 + rng.next_f32() * 0.4);
        }
        for _ in 0..2 {
            let v = rng.pick(cuisine.veggies);
            profile.insert((*v).to_string(), 0.45 + rng.next_f32() * 0.4);
        }
        let a = rng.pick(cuisine.aromas);
        profile.insert((*a).to_string(), 0.5);
        let s = rng.pick(cuisine.spices);
        profile.insert((*s).to_string(), 0.5);
        let diet_roll = rng.next_f32();
        if diet_roll < 0.12 {
            profile.insert("vegan".to_string(), 0.9);
        } else if diet_roll < 0.27 {
            profile.insert("vegetarian".to_string(), 0.9);
        } else if diet_roll < 0.34 {
            profile.insert("pescatarian".to_string(), 0.9);
        }
        if rng.chance(0.16) {
            profile.insert("gluten-free".to_string(), 0.9);
        }
        if rng.chance(0.12) {
            profile.insert("dairy-free".to_string(), 0.9);
        }
        if rng.chance(0.12) {
            profile.insert("low-carb".to_string(), 0.9);
        }
        if rng.chance(0.18) {
            profile.insert("high-protein".to_string(), 0.9);
        }
        if rng.chance(0.22) {
            profile.insert("spicy".to_string(), 0.8);
        }
        let time_roll = rng.next_f32();
        if time_roll < 0.3 {
            profile.insert("quick".to_string(), 0.9);
        } else if time_roll > 0.85 {
            profile.insert("weekend".to_string(), 0.9);
        }
        for _ in 0..2 {
            let m = rng.pick(MOOD_DEFS);
            profile.insert(m.id.to_string(), 0.6);
        }
        if rng.chance(0.3) {
            let t = rng.pick(TECHNIQUE_DEFS);
            profile.insert(t.id.to_string(), 0.7);
        }

        let mut added = false;
        for attempt in 0..16u64 {
            let seed = 0x51EE_D000 + step as u64 * 97 + attempt;
            let id = format!("seed-{:04}", id_counter);
            let recipe = generate(&profile, "simmer-kitchen", &id, seed, Origin::Seed);
            let sig = recipe.signature();
            if seen.contains(&sig) {
                continue;
            }
            // avoid awkward exact-duplicate titles even when tags differ slightly
            if recipes.iter().any(|r: &Recipe| r.title.eq_ignore_ascii_case(&recipe.title)) {
                continue;
            }
            seen.insert(sig);
            recipes.push(recipe);
            id_counter += 1;
            added = true;
            break;
        }
        let _ = added;
    }
    recipes
}

fn likes_for(store: &Store, interests: &[Interest], seed: u64) -> Vec<String> {
    let mut rng = Rng::new(seed);
    let user_tags: HashSet<&str> = interests.iter().map(|i| i.tag.as_str()).collect();
    let mut ranked: Vec<(f32, &str)> = store
        .recipes
        .iter()
        .map(|r| {
            let tags: HashSet<&str> = r.tags.iter().map(|t| t.as_str()).collect();
            let inter = user_tags.intersection(&tags).count() as f32;
            let union = user_tags.union(&tags).count() as f32;
            let jac = if union > 0.0 { inter / union } else { 0.0 };
            (jac, r.id.as_str())
        })
        .collect();
    ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let take = 13 + rng.range(8);
    let mut liked: Vec<String> = ranked
        .iter()
        .take(take.min(ranked.len()))
        .map(|(_, id)| id.to_string())
        .collect();
    if !store.recipes.is_empty() {
        let noise = &store.recipes[rng.range(store.recipes.len())].id;
        if !liked.contains(noise) {
            liked.push(noise.clone());
        }
    }
    liked
}

fn interests_from(tags: &[(&str, f32)]) -> Vec<Interest> {
    tags.iter()
        .map(|(t, w)| Interest {
            tag: t.to_string(),
            weight: *w,
        })
        .collect()
}

fn push_user(
    store: &mut Store,
    id: String,
    name: String,
    bio: String,
    tags: Vec<(&'static str, f32)>,
    preset: bool,
    with_likes: bool,
    seed: u64,
) {
    let interests = interests_from(&tags);
    let liked = if with_likes {
        likes_for(store, &interests, seed)
    } else {
        Vec::new()
    };
    store.users.push(User {
        id,
        name,
        bio,
        interests,
        liked,
        preset,
    });
}

fn presets() -> Vec<(&'static str, &'static str, &'static str, Vec<(&'static str, f32)>)> {
    vec![
        (
            "u-maya",
            "Maya Chen",
            "Weeknight Italian comfort, always with extra parmesan.",
            vec![
                ("italian", 0.95),
                ("pasta", 0.9),
                ("garlic", 0.75),
                ("parmesan", 0.7),
                ("comfort", 0.8),
                ("weeknight", 0.85),
                ("vegetarian", 0.6),
                ("tomato", 0.6),
            ],
        ),
        (
            "u-diego",
            "Diego Ramírez",
            "Spicy Mexican, high protein, very little patience.",
            vec![
                ("mexican", 0.95),
                ("spicy", 0.9),
                ("blackbeans", 0.8),
                ("chicken", 0.7),
                ("high-protein", 0.8),
                ("quick", 0.85),
                ("lime", 0.6),
                ("cilantro", 0.55),
            ],
        ),
        (
            "u-amina",
            "Amina Okafor",
            "Big West African pots, peanut stew, and good company.",
            vec![
                ("westafrican", 0.95),
                ("peanuts", 0.8),
                ("comfort", 0.85),
                ("one-pan", 0.7),
                ("chicken", 0.65),
                ("tomato", 0.6),
                ("weeknight", 0.7),
                ("smoky", 0.55),
            ],
        ),
        (
            "u-nia",
            "Nia Osei",
            "Cold-start profile: fermented Filipino-Peruvian, GF, low-carb, 15-minute dinners.",
            vec![
                ("filipino", 0.8),
                ("peruvian", 0.7),
                ("gluten-free", 0.9),
                ("low-carb", 0.85),
                ("fermenting", 0.8),
                ("quick", 0.7),
                ("cabbage", 0.5),
                ("lime", 0.6),
            ],
        ),
        (
            "u-elena",
            "Elena Rossi",
            "Mediterranean, plant-forward, and permanently lemon-powered.",
            vec![
                ("mediterranean", 0.9),
                ("vegan", 0.9),
                ("chickpeas", 0.8),
                ("fresh", 0.8),
                ("lemon", 0.75),
                ("quinoa", 0.6),
                ("no-cook", 0.7),
                ("tangy", 0.6),
            ],
        ),
    ]
}

pub fn populate(store: &mut Store) {
    // Real recipe text is the grounding corpus. The procedural seed generator
    // stays as a deterministic fallback for partial builds where the embedded
    // slice is missing or unexpectedly small.
    store.recipes = crate::real::recipes();
    if store.recipes.len() < 560 {
        let have = store.recipes.len();
        store.recipes
            .extend(seed_recipes().into_iter().take(560 - have));
    }

    let mut used_names: HashSet<String> = HashSet::new();

    for (id, name, bio, tags) in presets() {
        // Nia is the demo's true cold-start fixture: interests but zero history.
        let with_likes = id != "u-nia";
        push_user(
            store,
            id.to_string(),
            name.to_string(),
            bio.to_string(),
            tags,
            true,
            with_likes,
            0xA11CE + id.len() as u64,
        );
        used_names.insert(name.to_string());
    }

    let mut rng = Rng::new(0xBEEF_2026);
    let mut user_no = 0usize;
    for cluster in CLUSTERS {
        for _ in 0..cluster.count {
            let first = *rng.pick(FIRST);
            let last = *rng.pick(LAST);
            let mut name = format!("{} {}", first, last);
            if used_names.contains(&name) {
                name = format!("{} {} {}", first, last, user_no + 1);
            }
            used_names.insert(name.clone());
            let bio = (*rng.pick(cluster.bios)).to_string();

            let mut tags: Vec<(&'static str, f32)> = cluster
                .tags
                .iter()
                .map(|t| (*t, 0.55 + rng.next_f32() * 0.45))
                .collect();
            // Drop one core tag occasionally so clusters are not identical.
            if tags.len() > 4 && rng.chance(0.25) {
                let idx = rng.range(tags.len());
                tags.remove(idx);
            }
            // Add a little cross-cluster jitter.
            for _ in 0..(1 + rng.range(2)) {
                let extra = *rng.pick(JITTER);
                if !tags.iter().any(|(t, _)| *t == extra) {
                    tags.push((extra, 0.35 + rng.next_f32() * 0.35));
                }
            }
            user_no += 1;
            push_user(
                store,
                format!("u-{:04}", user_no),
                name,
                bio,
                tags,
                false,
                true,
                0x9000 + user_no as u64 * 37,
            );
        }
    }

    while store.users.len() < 200 {
        let first = *rng.pick(FIRST);
        let last = *rng.pick(LAST);
        let name = format!("{} {}", first, last);
        let mut tags: Vec<(&'static str, f32)> = Vec::new();
        for _ in 0..(5 + rng.range(3)) {
            let t = *rng.pick(JITTER);
            if !tags.iter().any(|(x, _)| *x == t) {
                tags.push((t, 0.4 + rng.next_f32() * 0.45));
            }
        }
        user_no += 1;
        push_user(
            store,
            format!("u-rand-{:03}", user_no),
            name,
            "Eclectic eater with a very random saved folder.".to_string(),
            tags,
            false,
            true,
            0xF00D + user_no as u64 * 71,
        );
    }
}

pub fn profile_for(user: &User) -> std::collections::HashMap<String, f32> {
    profile_map(&user.interests)
}
