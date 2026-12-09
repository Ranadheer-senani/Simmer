//! Grounding corpus.
//!
//! A curated slice of real recipes is embedded at compile time so the prototype
//! never needs a network call. The seed corpus is built from these recipes and
//! the generator uses their ingredient co-occurrence graph to keep its
//! "interesting" combinations plausible.
//!
//! Source: Food.com recipe text, distributed by the `Hieu-Pham/kaggle_food_recipes`
//! dataset on Hugging Face (CC BY-SA 3.0). See `engine/data/README.md` for the
//! attribution and the selection rules.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::analysis::{self, dish_emoji, Analysis};
use crate::domain::{Cover, Origin, Recipe};
use crate::rng::Rng;
use crate::taxonomy::{archetype, cuisine, technique_label, TECHNIQUE_DEFS};

const DATA: &str = include_str!("../data/real_recipes.json");
const DEFAULT_SOURCE: &str = "Food.com community recipe";
const DEFAULT_SOURCE_URL: &str =
    "https://www.kaggle.com/datasets/pes12017000148/food-ingredients-and-recipe-dataset-with-images";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRecipe {
    id: String,
    title: String,
    blurb: String,
    cuisine: String,
    dish: String,
    technique: String,
    servings: u32,
    time_min: u32,
    ingredients: Vec<String>,
    steps: Vec<String>,
    #[serde(default)]
    source: String,
    #[serde(default)]
    source_url: String,
}

fn built() -> &'static Vec<Recipe> {
    static RECIPES: OnceLock<Vec<Recipe>> = OnceLock::new();
    RECIPES.get_or_init(|| {
        let raw: Vec<RawRecipe> =
            serde_json::from_str(DATA).expect("embedded real_recipes.json must be valid");
        raw.into_iter().map(build).collect()
    })
}

fn build(raw: RawRecipe) -> Recipe {
    let cuisine_id = if cuisine(&raw.cuisine).is_some() {
        raw.cuisine
    } else {
        "fusion".to_string()
    };
    let dish = if archetype(&raw.dish).is_some() {
        raw.dish
    } else {
        "skillet".to_string()
    };
    let technique = if TECHNIQUE_DEFS.iter().any(|t| t.id == raw.technique) {
        raw.technique
    } else {
        "one-pan".to_string()
    };
    let seed = stable_seed(&raw.id);
    let hue = cuisine(&cuisine_id).map(|c| c.hue).unwrap_or(140);
    let mut rng = Rng::new(seed);

    let mut recipe = Recipe {
        id: raw.id,
        title: raw.title,
        blurb: raw.blurb,
        archetype: dish.clone(),
        cuisine: cuisine_id,
        diet: Vec::new(),
        time_min: raw.time_min,
        servings: raw.servings.max(1),
        ingredients: raw.ingredients,
        steps: raw.steps,
        tags: Vec::new(),
        origin: Origin::Seed,
        author: "simmer-kitchen".to_string(),
        based_on: Vec::new(),
        seed,
        cover: Cover {
            hue_a: hue,
            hue_b: (hue + 24 + rng.range(46) as u16) % 360,
            pattern: rng.range(18) as u8,
            glyph: dish_emoji(&dish).to_string(),
        },
        source: if raw.source.is_empty() {
            DEFAULT_SOURCE.to_string()
        } else {
            raw.source
        },
        source_url: if raw.source_url.is_empty() {
            DEFAULT_SOURCE_URL.to_string()
        } else {
            raw.source_url
        },
        analysis: Analysis::default(),
    };

    let mut analysis = analysis::analyze(&recipe);
    // The curated dish/technique labels are more reliable than the keyword
    // fallback, so keep them while leaving diet/macros derived from the text.
    analysis.dish_type = dish;
    analysis.technique = technique;
    analysis.estimated = false;
    recipe.analysis = analysis;

    recipe.diet = diet_tags(&recipe.analysis);
    recipe.tags = tags_for(&recipe);
    recipe
}

fn diet_tags(analysis: &Analysis) -> Vec<String> {
    let mut diet = Vec::new();
    if analysis.vegan {
        diet.push("vegan".to_string());
        diet.push("vegetarian".to_string());
    } else if analysis.vegetarian {
        diet.push("vegetarian".to_string());
    } else if analysis.pescatarian {
        diet.push("pescatarian".to_string());
    }
    if analysis.gluten_free {
        diet.push("gluten-free".to_string());
    }
    if analysis.dairy_free {
        diet.push("dairy-free".to_string());
    }
    if analysis.low_carb {
        diet.push("low-carb".to_string());
    }
    if analysis.high_protein {
        diet.push("high-protein".to_string());
    }
    diet
}

fn tags_for(recipe: &Recipe) -> Vec<String> {
    let mut tags = vec![
        recipe.cuisine.clone(),
        recipe.archetype.clone(),
        recipe.analysis.technique.clone(),
    ];
    for diet in &recipe.diet {
        tags.push(diet.clone());
    }
    tags.push(
        if recipe.time_min <= 20 {
            "quick"
        } else if recipe.time_min <= 40 {
            "weeknight"
        } else {
            "weekend"
        }
        .to_string(),
    );
    for id in &recipe.analysis.key_ingredients {
        tags.push(id.clone());
    }
    tags.sort();
    tags.dedup();
    tags
}

fn stable_seed(value: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in value.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The embedded real-world recipes, already shaped like seed cards.
pub fn recipes() -> Vec<Recipe> {
    built().clone()
}

pub fn count() -> usize {
    built().len()
}

/// How often two taxonomy ingredients appear together in the grounding corpus.
pub fn pair_support(a: &str, b: &str) -> u32 {
    if a == b {
        return 0;
    }
    static PAIRS: OnceLock<HashMap<(String, String), u32>> = OnceLock::new();
    let pairs = PAIRS.get_or_init(|| {
        let mut map: HashMap<(String, String), u32> = HashMap::new();
        for recipe in built() {
            let mut ids: Vec<&str> = Vec::new();
            for line in &recipe.ingredients {
                if let Some(id) = analysis::ingredient_id_for_line(line) {
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
            for i in 0..ids.len() {
                for j in (i + 1)..ids.len() {
                    let (left, right) = if ids[i] < ids[j] {
                        (ids[i], ids[j])
                    } else {
                        (ids[j], ids[i])
                    };
                    *map.entry((left.to_string(), right.to_string()))
                        .or_insert(0) += 1;
                }
            }
        }
        map
    });
    let (left, right) = if a < b { (a, b) } else { (b, a) };
    pairs
        .get(&(left.to_string(), right.to_string()))
        .copied()
        .unwrap_or(0)
}

/// Debug/UI helper: a short provenance label for a grounded card.
pub fn provenance(recipe: &Recipe) -> String {
    if recipe.source.is_empty() {
        format!("Grounding corpus · {}", technique_label(&recipe.analysis.technique))
    } else {
        recipe.source.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_corpus_is_present_and_unique() {
        let recipes = recipes();
        assert_eq!(recipes.len(), count());
        assert!(recipes.len() >= 500, "only {} real recipes", recipes.len());
        let mut ids = std::collections::HashSet::new();
        let mut titles = std::collections::HashSet::new();
        for recipe in &recipes {
            assert!(ids.insert(recipe.id.clone()), "duplicate id {}", recipe.id);
            assert!(
                titles.insert(recipe.title.to_lowercase()),
                "duplicate title {}",
                recipe.title
            );
            assert!(!recipe.source.is_empty());
            assert!(!recipe.analysis.dish_type.is_empty());
        }
    }

    #[test]
    fn cooccurrence_graph_has_real_pairs() {
        assert!(pair_support("garlic", "oliveoil") > 0);
        assert_eq!(pair_support("garlic", "garlic"), 0);
    }

    #[test]
    fn animal_ingredients_never_look_vegan() {
        // Guard against the classifier missing a meat/fish word in a real
        // ingredient line, which would let the vegan filter leak a steak.
        const ANIMAL: &[&str] = &[
            "chicken", "beef", "pork", "lamb", "bacon", "turkey", "sausage", "ham", "duck",
            "steak", "veal", "venison", "rabbit", "quail", "pheasant", "bison", "elk", "deer",
            "brisket", "chuck", "sirloin", "tenderloin", "ribeye", "pancetta", "guanciale",
            "lardo", "mortadella", "capicola", "soppressata", "pepperoni", "kielbasa",
            "bratwurst", "frankfurter", "oxtail", "meatball", "meatloaf", "prosciutto",
            "salami", "chorizo", "liver", "fish", "salmon", "shrimp", "prawn", "tuna",
            "anchovy", "anchovies", "cod", "trout", "sardine", "seafood", "shellfish", "crab",
            "crabmeat", "squid", "calamari", "mackerel", "scallop", "clam", "mussel", "oyster",
            "lobster", "octopus", "tilapia", "halibut", "catfish", "bass", "snapper", "herring",
            "eel", "crawfish", "crayfish", "swordfish", "whitefish", "monkfish", "flounder",
            "branzino", "caviar",
        ];
        for recipe in recipes() {
            let animal = std::iter::once(&recipe.title)
                .chain(recipe.ingredients.iter())
                .find(|line| {
                    let lower = line.to_lowercase();
                    // "oyster" in a mushroom list is not seafood; the engine's
                    // taxonomy match already handles such lines.
                    if lower.contains("mushroom") {
                        return false;
                    }
                    lower.split(|c: char| !c.is_alphanumeric()).any(|token| {
                        ANIMAL.iter().any(|word| {
                            token == *word
                                || token
                                    .strip_suffix('s')
                                    .map(|singular| singular == *word)
                                    .unwrap_or(false)
                        })
                    })
                });
            if let Some(line) = animal {
                assert!(
                    !recipe.analysis.vegan,
                    "{} is marked vegan but has {:?}",
                    recipe.title,
                    line
                );
                assert_ne!(
                    recipe.analysis.diet_kind, "vegetarian",
                    "{} is marked vegetarian but has {:?}",
                    recipe.title, line
                );
            }
            let non_vegan = recipe.ingredients.iter().find(|line| {
                let lower = line.to_lowercase();
                lower.split(|c: char| !c.is_alphanumeric()).any(|token| {
                    matches!(
                        token,
                        "cheddar"
                            | "parmesan"
                            | "mozzarella"
                            | "feta"
                            | "paneer"
                            | "yogurt"
                            | "buttermilk"
                            | "gruyere"
                            | "ricotta"
                            | "mascarpone"
                            | "egg"
                            | "honey"
                    )
                })
            });
            if let Some(line) = non_vegan {
                assert!(
                    !recipe.analysis.vegan,
                    "{} is marked vegan but has {:?}",
                    recipe.title,
                    line
                );
            }
        }
    }
}
