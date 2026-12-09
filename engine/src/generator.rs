use std::collections::HashMap;

use crate::analysis::{self, Analysis};
use crate::domain::{Cover, Interest, Origin, Recipe};
use crate::filters::Filters;
use crate::real;
use crate::rng::Rng;
use crate::taxonomy::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DietMode {
    Omnivore,
    Pescatarian,
    Vegetarian,
    Vegan,
}

#[derive(Clone, Debug)]
pub struct Prefs {
    pub diet: DietMode,
    pub gluten_free: bool,
    pub dairy_free: bool,
    pub low_carb: bool,
    pub high_protein: bool,
    pub spicy: bool,
    pub quick: bool,
    pub project: bool,
    pub non_veg: bool,
    pub mood: Option<String>,
}

pub fn profile_map(interests: &[Interest]) -> HashMap<String, f32> {
    let mut map = HashMap::new();
    for i in interests {
        map.insert(i.tag.clone(), i.weight.clamp(0.0, 1.0));
    }
    map
}

fn weight(profile: &HashMap<String, f32>, tag: &str) -> f32 {
    profile.get(tag).copied().unwrap_or(0.0)
}

pub fn prefs_from(profile: &HashMap<String, f32>) -> Prefs {
    let dietary = |tag: &str| weight(profile, tag) >= 0.35;
    let diet = if dietary("vegan") {
        DietMode::Vegan
    } else if dietary("vegetarian") {
        DietMode::Vegetarian
    } else if dietary("pescatarian") {
        DietMode::Pescatarian
    } else {
        DietMode::Omnivore
    };
    let mood = MOOD_DEFS
        .iter()
        .filter(|m| weight(profile, m.id) > 0.3)
        .max_by(|a, b| {
            weight(profile, a.id)
                .partial_cmp(&weight(profile, b.id))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|m| m.id.to_string());
    Prefs {
        diet,
        gluten_free: dietary("gluten-free"),
        dairy_free: dietary("dairy-free"),
        low_carb: dietary("low-carb"),
        high_protein: dietary("high-protein"),
        spicy: weight(profile, "spicy") >= 0.3,
        quick: weight(profile, "quick") >= 0.35,
        project: weight(profile, "weekend") >= 0.5,
        non_veg: false,
        mood,
    }
}

fn prefs_with_filters(profile: &HashMap<String, f32>, filters: &Filters) -> Prefs {
    let mut prefs = prefs_from(profile);
    match filters.diet_mode() {
        Some("vegan") => prefs.diet = DietMode::Vegan,
        Some("vegetarian") => {
            if matches!(prefs.diet, DietMode::Omnivore | DietMode::Pescatarian) {
                prefs.diet = DietMode::Vegetarian;
            }
        }
        Some("pescatarian") => {
            if prefs.diet == DietMode::Omnivore {
                prefs.diet = DietMode::Pescatarian;
            }
        }
        Some("non-veg") => {
            // An explicit non-veg request overrides a plant-based profile
            // preference; otherwise the generator would keep picking cheese
            // and eggs and the card would fail the filter.
            prefs.diet = DietMode::Omnivore;
            prefs.non_veg = true;
        }
        _ => {}
    }
    prefs.gluten_free |= filters.gluten_free;
    prefs.dairy_free |= filters.dairy_free;
    prefs.low_carb |= filters.low_carb;
    prefs.high_protein |= filters.high_protein;
    if filters.max_time > 0 && filters.max_time <= 25 {
        prefs.quick = true;
    }
    prefs
}

pub fn ingredient_allowed(i: &Ingredient, p: &Prefs) -> bool {
    if p.diet == DietMode::Vegan && i.flags & (MEAT | DAIRY | EGG | HONEY) != 0 {
        return false;
    }
    if p.diet == DietMode::Vegetarian && i.flags & MEAT != 0 {
        return false;
    }
    if p.diet == DietMode::Pescatarian && i.flags & MEAT != 0 && i.flags & FISH == 0 {
        return false;
    }
    if p.gluten_free && i.flags & GLUTEN != 0 {
        return false;
    }
    if p.dairy_free && i.flags & DAIRY != 0 {
        return false;
    }
    if p.low_carb && i.flags & CARB != 0 {
        return false;
    }
    true
}

fn fits(mode: DietMode, ings: &[&Ingredient]) -> bool {
    ings.iter().all(|i| match mode {
        DietMode::Vegan => i.flags & (MEAT | DAIRY | EGG | HONEY) == 0,
        DietMode::Vegetarian => i.flags & MEAT == 0,
        DietMode::Pescatarian => i.flags & MEAT == 0 || i.flags & FISH != 0,
        DietMode::Omnivore => true,
    })
}

fn gluten_free(ings: &[&Ingredient]) -> bool {
    ings.iter().all(|i| i.flags & GLUTEN == 0)
}

fn dairy_free(ings: &[&Ingredient]) -> bool {
    ings.iter().all(|i| i.flags & DAIRY == 0)
}

fn low_carb(ings: &[&Ingredient]) -> bool {
    ings.iter().all(|i| i.flags & CARB == 0)
}

fn weighted_index(rng: &mut Rng, weights: &[f32]) -> usize {
    let total: f32 = weights.iter().filter(|w| **w > 0.0).sum();
    if total <= 0.0 {
        return rng.range(weights.len().max(1));
    }
    let mut r = rng.next_f32() * total;
    for (i, w) in weights.iter().enumerate() {
        if *w <= 0.0 {
            continue;
        }
        if r < *w {
            return i;
        }
        r -= *w;
    }
    weights.len().saturating_sub(1)
}

fn choose_cuisine(rng: &mut Rng, profile: &HashMap<String, f32>) -> &'static CuisineProfile {
    let weights: Vec<f32> = CUISINES
        .iter()
        .map(|c| {
            let w = weight(profile, c.id);
            if w > 0.02 {
                w.powf(1.6)
            } else {
                0.0
            }
        })
        .collect();
    if weights.iter().all(|w| *w <= 0.0) {
        return rng.pick(CUISINES);
    }
    &CUISINES[weighted_index(rng, &weights)]
}

fn choose_arch(
    rng: &mut Rng,
    cuisine: &CuisineProfile,
    profile: &HashMap<String, f32>,
    prefs: &Prefs,
    filters: &Filters,
) -> &'static ArchetypeProfile {
    if !filters.dish.is_empty() {
        if let Some(forced) = archetype(&filters.dish) {
            return forced;
        }
    }
    let technique_allowed: Option<&[&str]> = match filters.technique.as_str() {
        "one-pan" => Some(&["skillet", "pasta", "noodles"]),
        "sheet-pan" => Some(&["traybake"]),
        "no-cook" => Some(&["salad", "wrap", "sandwich"]),
        "slow-cook" => Some(&["stew", "curry", "soup"]),
        "meal-prep" => Some(&["bowl"]),
        "grilling" => Some(&["grill"]),
        "baking" => Some(&["bake"]),
        "steaming" => Some(&["bowl", "soup"]),
        "fermenting" => Some(&["salad", "wrap"]),
        _ => None,
    };
    let mut weights: Vec<f32> = ARCHETYPES
        .iter()
        .map(|a| {
            if let Some(allowed) = technique_allowed {
                if !allowed.contains(&a.id) {
                    return 0.0;
                }
            }
            let mut w = arch_affinity(cuisine.id, a.id);
            let technique =
                weight(profile, "one-pan") * if matches!(a.id, "skillet" | "pasta" | "noodles" | "curry") { 1.0 } else { 0.0 }
                    + weight(profile, "sheet-pan") * if a.id == "traybake" { 1.8 } else { 0.0 }
                    + weight(profile, "no-cook") * if matches!(a.id, "salad" | "wrap" | "sandwich") { 1.6 } else { 0.0 }
                    + weight(profile, "slow-cook") * if matches!(a.id, "stew" | "soup" | "curry") { 1.5 } else { 0.0 }
                    + weight(profile, "meal-prep") * if a.id == "bowl" { 1.3 } else { 0.0 }
                    + weight(profile, "grilling") * if a.id == "traybake" { 0.9 } else { 0.0 }
                    + weight(profile, "baking") * if a.id == "traybake" { 0.5 } else { 0.0 };
            w += technique * 0.8;
            if prefs.quick {
                w *= match a.id {
                    "stew" => 0.0,
                    "soup" | "traybake" | "curry" => 0.45,
                    "salad" | "wrap" | "sandwich" => 1.5,
                    _ => 1.0,
                };
            }
            if prefs.project {
                w *= match a.id {
                    "stew" => 1.8,
                    "soup" | "curry" | "traybake" => 1.3,
                    "salad" | "wrap" | "sandwich" => 0.5,
                    _ => 1.0,
                };
            }
            w.max(0.0)
        })
        .collect();
    if weights.iter().all(|w| *w <= 0.0) {
        weights = vec![1.0; ARCHETYPES.len()];
    }
    &ARCHETYPES[weighted_index(rng, &weights)]
}

fn pick_one(
    rng: &mut Rng,
    ids: &[&'static str],
    prefs: &Prefs,
    used: &[&'static str],
) -> Option<&'static Ingredient> {
    let candidates: Vec<&'static Ingredient> = ids
        .iter()
        .filter_map(|id| ingredient(id))
        .filter(|i| ingredient_allowed(i, prefs) && !used.iter().any(|u| *u == i.id))
        .collect();
    if candidates.is_empty() {
        return None;
    }
    if used.is_empty() {
        return Some(candidates[rng.range(candidates.len())]);
    }
    // Grounding: prefer ingredients that have appeared alongside something
    // already chosen in the real-recipe corpus. This keeps a creative swap
    // plausible instead of pairing, say, mulberries with gochujang just
    // because both happen to be in the taxonomy.
    let supported: Vec<&'static Ingredient> = candidates
        .iter()
        .copied()
        .filter(|candidate| {
            used.iter()
                .any(|anchor| real::pair_support(candidate.id, anchor) > 0)
        })
        .collect();
    let pool: &[&'static Ingredient] = if supported.is_empty() {
        &candidates
    } else {
        &supported
    };
    Some(pool[rng.range(pool.len())])
}

fn pick_or(
    rng: &mut Rng,
    ids: &[&'static str],
    fallback: &[&'static str],
    prefs: &Prefs,
    used: &[&'static str],
) -> &'static Ingredient {
    pick_one(rng, ids, prefs, used)
        .or_else(|| pick_one(rng, fallback, prefs, used))
        .or_else(|| ingredient("mushroom"))
        .expect("mushroom ingredient must exist")
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = String::new();
                    out.extend(first.to_uppercase());
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn sauce_title(id: &str) -> String {
    match id {
        "tomato" | "tomatopaste" => "Tomato".to_string(),
        "oliveoil" => "Olive Oil".to_string(),
        "peanutbutter" => "Peanut".to_string(),
        "fishsauce" => "Fish Sauce".to_string(),
        "sesameoil" => "Sesame".to_string(),
        _ => title_case(ingredient_label(id)),
    }
}

struct Comp {
    cuisine: &'static CuisineProfile,
    arch: &'static ArchetypeProfile,
    protein: &'static Ingredient,
    veg: Vec<&'static Ingredient>,
    base: Option<&'static Ingredient>,
    aroma: &'static Ingredient,
    sauce: &'static Ingredient,
    spice: &'static Ingredient,
    finish: &'static Ingredient,
    acid: &'static Ingredient,
    oil: &'static Ingredient,
    time: u32,
    prefs: Prefs,
}

fn title_for(c: &Comp) -> String {
    let protein = title_case(c.protein.label);
    let veg = c.veg.first().map(|v| title_case(v.label)).unwrap_or_else(|| "Vegetables".to_string());
    let base = c
        .base
        .map(|b| title_case(b.label))
        .unwrap_or_else(|| "Rice".to_string());
    let sauce = sauce_title(c.sauce.id);
    let spice = title_case(c.spice.label);
    let aroma = title_case(c.aroma.label);
    let finish = title_case(c.finish.label);
    let cuisine = c.cuisine.label;
    match c.arch.id {
        "skillet" => format!("{} & {} Skillet with {}", protein, veg, sauce),
        "bowl" => format!("{} {} Bowl with {}", cuisine, protein, veg),
        "traybake" => format!("Roasted {} Traybake with {} & {}", veg, protein, spice),
        "soup" => format!("{} & {} Soup with {}", veg, protein, aroma),
        "salad" => format!("{} Salad with {} & {}", veg, protein, finish),
        "wrap" => format!("{} {} Wrap with {}", cuisine, protein, veg),
        "pasta" => format!("{} {} with {}", sauce, base, veg),
        "curry" => format!("{} {} Curry with {}", spice, protein, veg),
        "noodles" => format!("{} {} {} with {}", cuisine, protein, base, veg),
        "stew" => format!("{} {} & {} Stew", spice, protein, veg),
        "sandwich" => format!("{} Sandwich with {} & {}", protein, veg, sauce),
        "grill" => format!("Charred {} & {} with {}", protein, veg, finish),
        "bake" => format!("Baked {} & {} with {}", protein, veg, spice),
        _ => format!("{} {} with {}", protein, veg, cuisine),
    }
}

fn fill(template: &str, c: &Comp) -> String {
    let veg1 = c.veg.first().map(|v| v.label).unwrap_or("vegetables");
    let veg2 = c.veg.get(1).map(|v| v.label).unwrap_or(veg1);
    let base = c.base.map(|b| b.label).unwrap_or("rice");
    template
        .replace("{protein}", c.protein.label)
        .replace("{veg2}", veg2)
        .replace("{veg}", veg1)
        .replace("{base}", base)
        .replace("{sauce}", c.sauce.label)
        .replace("{spice}", c.spice.label)
        .replace("{finish}", c.finish.label)
        .replace("{acid}", c.acid.label)
        .replace("{oil}", c.oil.label)
        .replace("{aroma}", c.aroma.label)
        .replace("{stock}", "vegetable stock")
        .replace("{cuisine}", c.cuisine.label)
}

fn steps_for(c: &Comp) -> Vec<String> {
    let templates: &[&str] = match c.arch.id {
        "skillet" => &[
            "Heat {oil} in a wide skillet over medium-high heat.",
            "Add {aroma} and cook for 1–2 minutes, until fragrant.",
            "Stir in {spice} and {protein}; sear for 4–5 minutes.",
            "Add {veg} and {veg2} and cook until just tender, about 5 minutes.",
            "Pour in {sauce}, scrape up the browned bits, and simmer for 3 minutes.",
            "Finish with {finish} and a squeeze of {acid}. Taste and adjust salt.",
        ],
        "bowl" => &[
            "Cook {base} according to the package directions; fluff and keep warm.",
            "Toss {protein} with {spice}, {oil}, and a pinch of salt.",
            "Sear or roast the {protein} until cooked through, 6–8 minutes.",
            "Whisk {sauce} with {acid} and 2 tbsp water to make a dressing.",
            "Pile {base}, {veg}, and {veg2} into bowls, then add the {protein}.",
            "Spoon over the dressing and finish with {finish}.",
        ],
        "traybake" => &[
            "Heat the oven to 220°C / 425°F.",
            "Toss {veg} and {veg2} with {oil}, {spice}, and salt on a large tray.",
            "Nestle in the {protein} and roast for 20–25 minutes, turning once.",
            "Whisk {sauce} with {acid} while the tray roasts.",
            "Drizzle the tray with the sauce and scatter over {finish}.",
        ],
        "soup" => &[
            "Warm {oil} in a pot over medium heat.",
            "Add {aroma} and cook until soft, about 5 minutes.",
            "Stir in {spice} and {protein}; cook for 2 minutes.",
            "Add {veg}, {veg2}, and {stock}; bring to a gentle simmer.",
            "Simmer for 20 minutes, until everything is tender.",
            "Finish with {finish} and a squeeze of {acid}.",
        ],
        "salad" => &[
            "Whisk {sauce} with {acid}, {oil}, salt, and pepper.",
            "Toss {veg} and {veg2} with half the dressing in a large bowl.",
            "Cook the {protein} with {spice} until browned and cooked through.",
            "Arrange the {protein} over the vegetables.",
            "Scatter {finish} and spoon over the remaining dressing.",
        ],
        "wrap" => &[
            "Warm {base} in a dry pan for 30 seconds on each side.",
            "Toss {protein} with {spice} and {oil}; cook until browned.",
            "Mix {veg} and {veg2} with {acid} and a pinch of salt.",
            "Spread {sauce} over the {base}.",
            "Fill with the {protein} and vegetables, roll tightly, and finish with {finish}.",
        ],
        "pasta" => &[
            "Bring a large pot of salted water to a boil; cook {base} until al dente.",
            "Meanwhile, warm {oil} in a pan and add {aroma}.",
            "Add {protein} and {spice}; cook until browned.",
            "Stir in {veg}, {veg2}, and {sauce}; simmer for 5 minutes.",
            "Toss with the drained {base} and a splash of cooking water.",
            "Finish with {finish} and a squeeze of {acid}.",
        ],
        "curry" => &[
            "Cook {base} according to the package directions.",
            "Warm {oil} in a deep pan; add {aroma} and cook for 2 minutes.",
            "Stir in {spice} and cook for 30 seconds, until fragrant.",
            "Add {protein} and {veg}; coat well.",
            "Pour in {sauce} and 1 cup water; simmer for 15–20 minutes.",
            "Finish with {finish} and {acid}; serve over {base}.",
        ],
        "noodles" => &[
            "Soak or cook {base} according to the package; drain.",
            "Whisk {sauce}, {acid}, and 2 tbsp water into a sauce.",
            "Stir-fry {protein} with {spice} in {oil} until browned.",
            "Add {veg} and {veg2} and cook until crisp-tender.",
            "Toss in the {base} and sauce; heat through.",
            "Finish with {finish}.",
        ],
        "stew" => &[
            "Warm {oil} in a heavy pot over medium heat.",
            "Add {aroma} and cook until soft, about 6 minutes.",
            "Stir in {spice}, then add {protein} and brown on all sides.",
            "Add {veg}, {veg2}, {sauce}, and {stock}; bring to a simmer.",
            "Cover and cook gently for 30–40 minutes, until tender.",
            "Finish with {finish} and a squeeze of {acid}.",
        ],
        "sandwich" => &[
            "Toast {base} until crisp.",
            "Cook {protein} with {spice} and {oil} until done.",
            "Mix {veg} and {veg2} with {acid} and a pinch of salt.",
            "Spread {sauce} on the toast.",
            "Layer with the {protein} and vegetables; finish with {finish}.",
        ],
        "grill" => &[
            "Heat a grill or griddle pan until smoking hot.",
            "Toss {veg} and {veg2} with {oil}, {spice}, and salt.",
            "Grill the {protein} for 4–5 minutes per side, until charred.",
            "Grill the vegetables until tender and marked, about 6 minutes.",
            "Rest the {protein}, then slice and arrange with the vegetables.",
            "Spoon over {sauce} and finish with {finish} and {acid}.",
        ],
        "bake" => &[
            "Heat the oven to 200°C / 400°F and oil a baking dish.",
            "Toss {veg} and {veg2} with {oil}, {spice}, and salt.",
            "Layer the vegetables and {protein} in the dish.",
            "Pour over {sauce} and cover with foil.",
            "Bake for 25–30 minutes, then uncover and bake 10 minutes more.",
            "Finish with {finish} and a squeeze of {acid}.",
        ],
        _ => &[
            "Warm {oil} in a pan and add {aroma}.",
            "Add {protein}, {veg}, and {spice}; cook until browned.",
            "Pour in {sauce} and simmer until everything is tender.",
            "Finish with {finish} and {acid}.",
        ],
    };
    templates.iter().map(|t| fill(t, c)).collect()
}

fn mood_label(c: &Comp) -> String {
    if let Some(m) = &c.prefs.mood {
        if let Some(def) = MOOD_DEFS.iter().find(|d| d.id == m) {
            return def.label.to_lowercase();
        }
    }
    match c.arch.id {
        "stew" | "soup" | "curry" => "comforting".to_string(),
        "salad" | "wrap" => "bright".to_string(),
        "traybake" | "grill" => "caramelized".to_string(),
        "bake" => "cozy".to_string(),
        _ => "weeknight".to_string(),
    }
}

fn technique_tag(c: &Comp) -> &'static str {
    match c.arch.id {
        "traybake" => "sheet-pan",
        "salad" | "wrap" | "sandwich" => "no-cook",
        "stew" => "slow-cook",
        "soup" | "curry" => {
            if c.time >= 40 {
                "slow-cook"
            } else {
                "one-pan"
            }
        }
        "bowl" => "meal-prep",
        "grill" => "grilling",
        "bake" => "baking",
        _ => "one-pan",
    }
}

fn build_tags(c: &Comp, ings: &[&Ingredient]) -> (Vec<String>, Vec<String>) {
    let mut tags: Vec<String> = Vec::new();
    let mut diet: Vec<String> = Vec::new();
    let push = |list: &mut Vec<String>, tag: &str| {
        if !list.iter().any(|t| t == tag) {
            list.push(tag.to_string());
        }
    };

    push(&mut tags, c.cuisine.id);
    push(&mut tags, c.arch.id);
    if fits(DietMode::Vegan, ings) {
        push(&mut diet, "vegan");
    } else if fits(DietMode::Vegetarian, ings) {
        push(&mut diet, "vegetarian");
    } else if fits(DietMode::Pescatarian, ings) {
        push(&mut diet, "pescatarian");
    }
    if gluten_free(ings) {
        push(&mut diet, "gluten-free");
    }
    if dairy_free(ings) {
        push(&mut diet, "dairy-free");
    }
    if low_carb(ings) {
        push(&mut diet, "low-carb");
    }
    if c.protein.flags & (MEAT | LEGUME) != 0 {
        push(&mut diet, "high-protein");
    }
    for d in &diet {
        push(&mut tags, d);
    }

    push(&mut tags, technique_tag(c));
    if ings
        .iter()
        .any(|i| matches!(i.id, "kimchi" | "sauerkraut" | "miso" | "gochujang"))
    {
        push(&mut tags, "fermenting");
    }
    if c.time <= 20 {
        push(&mut tags, "quick");
    } else if c.time <= 35 {
        push(&mut tags, "weeknight");
    } else {
        push(&mut tags, "weekend");
    }

    // mood-derived tags
    if c.time >= 40 || matches!(c.arch.id, "stew" | "soup" | "curry" | "traybake") {
        push(&mut tags, "comfort");
        push(&mut tags, "cozy");
    }
    if matches!(c.arch.id, "salad" | "wrap" | "bowl") {
        push(&mut tags, "fresh");
    }
    if c.prefs.spicy {
        push(&mut tags, "spicy");
    }
    if c.spice.id == "paprika" || c.cuisine.id == "american" {
        push(&mut tags, "smoky");
    }
    if matches!(c.acid.id, "lemon" | "lime") || c.spice.id == "sumac" {
        push(&mut tags, "tangy");
    }
    if matches!(c.sauce.id, "miso" | "soy" | "tamari" | "gochujang" | "fishsauce" | "tahini") {
        push(&mut tags, "umami");
    }
    if matches!(c.sauce.id, "honey" | "maple") {
        push(&mut tags, "sweet");
    }
    for i in ings {
        push(&mut tags, i.id);
    }
    if c.prefs.high_protein && !diet.iter().any(|d| d == "high-protein") {
        push(&mut tags, "high-protein");
        push(&mut diet, "high-protein");
    }
    (tags, diet)
}

pub fn generate(
    profile: &HashMap<String, f32>,
    author: &str,
    id: &str,
    seed: u64,
    origin: Origin,
) -> Recipe {
    generate_with(profile, author, id, seed, origin, &Filters::default())
}

pub fn generate_with(
    profile: &HashMap<String, f32>,
    author: &str,
    id: &str,
    seed: u64,
    origin: Origin,
    filters: &Filters,
) -> Recipe {
    let mut rng = Rng::new(seed);
    let prefs = prefs_with_filters(profile, filters);
    let cuisine = choose_cuisine(&mut rng, profile);
    let arch = choose_arch(&mut rng, cuisine, profile, &prefs, filters);

    let mut used: Vec<&'static str> = Vec::new();

    // Protein: prefer the cuisine's own list, then a broadly compatible fallback.
    let protein_fallback: &[&'static str] = &[
        "tofu", "lentils", "chickpeas", "whitebeans", "blackbeans", "mushroom", "eggs", "paneer", "tempeh",
    ];
    let protein = if prefs.non_veg {
        let meats: &[&str] = &[
            "chicken", "beef", "pork", "lamb", "bacon", "salmon", "shrimp", "whitefish", "tuna",
        ];
        pick_one(&mut rng, meats, &prefs, &used)
            .or_else(|| pick_one(&mut rng, cuisine.proteins, &prefs, &used))
            .unwrap_or_else(|| ingredient("chicken").expect("chicken"))
    } else {
        pick_or(&mut rng, cuisine.proteins, protein_fallback, &prefs, &used)
    };
    used.push(protein.id);

    // Base (only for formats that sit on one).
    let low_carb_bases: &[&'static str] = &["cauliflowerrice", "lettuce", "zoodles"];
    let generic_bases: &[&'static str] = &["rice", "quinoa", "polenta", "potato", "cauliflowerrice", "lettuce"];
    let base = if arch.uses_base {
        let preferred = if prefs.low_carb { low_carb_bases } else { cuisine.bases };
        let base = pick_or(&mut rng, preferred, generic_bases, &prefs, &used);
        used.push(base.id);
        Some(base)
    } else {
        None
    };

    // Vegetables / fruit.
    let veg_fallback: &[&'static str] = &["spinach", "zucchini", "bellpepper", "tomato", "mushroom", "cabbage", "broccoli"];
    let mut veg: Vec<&'static Ingredient> = Vec::new();
    if let Some(v) = pick_one(&mut rng, cuisine.veggies, &prefs, &used) {
        used.push(v.id);
        veg.push(v);
    }
    if let Some(v) = pick_one(&mut rng, cuisine.veggies, &prefs, &used) {
        used.push(v.id);
        veg.push(v);
    } else if let Some(v) = pick_one(&mut rng, veg_fallback, &prefs, &used) {
        used.push(v.id);
        veg.push(v);
    }
    if veg.is_empty() {
        let v = ingredient("spinach").expect("spinach");
        used.push(v.id);
        veg.push(v);
    }

    let aromas: &[&'static str] = &["garlic", "onion", "ginger", "scallion"];
    let aroma = pick_or(&mut rng, cuisine.aromas, aromas, &prefs, &used);
    used.push(aroma.id);

    let sauces: &[&'static str] = &["oliveoil", "tomato", "tahini", "coconut", "tamari", "tomatopaste", "yogurt"];
    let sauce = pick_or(&mut rng, cuisine.sauces, sauces, &prefs, &used);
    used.push(sauce.id);

    let spicy_spices: &[&'static str] = &["chiliflakes", "berbere", "harissa", "chili", "gochujang"];
    let spices: &[&'static str] = &["paprika", "cumin", "chiliflakes", "coriander", "sumac", "berbere"];
    let spice = if prefs.spicy {
        pick_or(&mut rng, spicy_spices, spices, &prefs, &used)
    } else {
        pick_or(&mut rng, cuisine.spices, spices, &prefs, &used)
    };
    used.push(spice.id);

    let finishes: &[&'static str] = &["cilantro", "parsley", "scallion", "sesame", "lemon", "oliveoil"];
    let finish = pick_or(&mut rng, cuisine.finishes, finishes, &prefs, &used);
    used.push(finish.id);

    let acids: &[&'static str] = &["lemon", "lime"];
    let acid = pick_or(&mut rng, cuisine.acids, acids, &prefs, &used);
    used.push(acid.id);

    let asian = matches!(
        cuisine.id,
        "korean" | "japanese" | "chinese" | "thai" | "vietnamese" | "filipino"
    );
    let oil = if asian {
        ingredient("sesameoil").unwrap()
    } else {
        ingredient("oliveoil").unwrap()
    };

    let base_time = if prefs.quick {
        17
    } else if prefs.project {
        55
    } else {
        30
    };
    let mut time = base_time + arch.time_delta;
    if prefs.quick {
        time = time.min(25);
    }
    if prefs.project {
        time = time.max(40);
    }
    let mut time = (((time.max(10) + 2) / 5) * 5) as u32;
    if filters.max_time > 0 {
        time = time.min(filters.max_time.max(5));
    }

    let comp = Comp {
        cuisine,
        arch,
        protein,
        veg,
        base,
        aroma,
        sauce,
        spice,
        finish,
        acid,
        oil,
        time,
        prefs,
    };

    // Ingredient list (ordered like a recipe).
    let mut ings: Vec<&'static Ingredient> = Vec::new();
    ings.push(comp.protein);
    if let Some(b) = comp.base {
        ings.push(b);
    }
    for v in &comp.veg {
        ings.push(v);
    }
    ings.push(comp.aroma);
    ings.push(comp.sauce);
    ings.push(comp.spice);
    ings.push(comp.finish);
    ings.push(comp.acid);
    ings.push(comp.oil);
    if matches!(comp.arch.id, "soup" | "stew" | "curry") {
        ings.push(ingredient("stock").unwrap());
    }
    // Stable order and no duplicates.
    let mut unique: Vec<&'static Ingredient> = Vec::new();
    for i in ings {
        if !unique.iter().any(|u| u.id == i.id) {
            unique.push(i);
        }
    }

    let (tags, diet) = build_tags(&comp, &unique);
    let title = title_for(&comp);
    let blurb = format!(
        "A {} {} {} built around {}, {}, and {} — ready in {} minutes.",
        mood_label(&comp),
        comp.cuisine.label.to_lowercase(),
        comp.arch.label,
        comp.protein.label,
        comp.veg[0].label,
        comp.sauce.label,
        comp.time
    );

    let pattern = rng.range(6) as u8;
    let glyph = *rng.pick(&[
        comp.arch.emoji,
        comp.protein.emoji,
        comp.cuisine.emoji,
        comp.veg[0].emoji,
    ]);
    let cover = Cover {
        hue_a: comp.cuisine.hue,
        hue_b: (comp.cuisine.hue + 30 + rng.range(70) as u16) % 360,
        pattern,
        glyph: glyph.to_string(),
    };

    let mut based_on: Vec<String> = profile
        .iter()
        .filter(|(_, w)| **w > 0.15)
        .map(|(k, _)| k.clone())
        .collect();
    based_on.sort();
    based_on.truncate(8);

    let mut recipe = Recipe {
        id: id.to_string(),
        title,
        blurb,
        archetype: comp.arch.id.to_string(),
        cuisine: comp.cuisine.id.to_string(),
        diet,
        time_min: comp.time,
        servings: 2,
        ingredients: unique
            .iter()
            .map(|i| format!("{} {}", i.qty, i.label))
            .collect(),
        steps: steps_for(&comp),
        tags,
        origin,
        author: author.to_string(),
        based_on,
        seed,
        cover,
        source: String::new(),
        source_url: String::new(),
        analysis: Analysis::default(),
    };
    let mut analysis = analysis::analyze(&recipe);
    analysis.dish_type = comp.arch.id.to_string();
    analysis.technique = technique_tag(&comp).to_string();
    analysis.estimated = false;
    recipe.analysis = analysis;
    recipe
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(tags: &[&str]) -> HashMap<String, f32> {
        tags.iter().map(|t| (t.to_string(), 0.8)).collect()
    }

    #[test]
    fn generated_recipe_is_deterministic() {
        let p = profile(&["korean", "spicy", "tofu", "quick", "vegan"]);
        let a = generate(&p, "u1", "gen-1", 42, Origin::Generated);
        let b = generate(&p, "u1", "gen-1", 42, Origin::Generated);
        assert_eq!(a.title, b.title);
        assert_eq!(a.ingredients, b.ingredients);
        assert_eq!(a.steps, b.steps);
        assert_eq!(a.tags, b.tags);
    }

    #[test]
    fn vegan_request_is_satisfied() {
        for seed in 0..80 {
            let p = profile(&["italian", "vegan", "gluten-free", "quick"]);
            let r = generate(&p, "u1", "gen-2", seed, Origin::Generated);
            assert!(r.tags.iter().any(|t| t == "vegan"), "seed {seed}: {:?}", r.tags);
            assert!(r.tags.iter().any(|t| t == "gluten-free"), "seed {seed}: {:?}", r.tags);
        }
    }

    #[test]
    fn low_carb_requests_avoid_starch() {
        for seed in 0..80 {
            let p = profile(&["peruvian", "low-carb", "dairy-free"]);
            let r = generate(&p, "u1", "gen-3", seed, Origin::Generated);
            assert!(r.tags.iter().any(|t| t == "low-carb"), "seed {seed}: {:?}", r.tags);
        }
    }

    #[test]
    fn recipes_have_ingredients_and_steps() {
        for seed in 0..50 {
            let p = profile(&["ethiopian", "vegetarian", "spicy", "weekend"]);
            let r = generate(&p, "u1", "gen-4", seed, Origin::Generated);
            assert!(r.ingredients.len() >= 6);
            assert!(r.steps.len() >= 5);
            assert!(r.time_min >= 10);
        }
    }
}
