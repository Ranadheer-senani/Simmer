use serde::{Deserialize, Serialize};

use crate::domain::{Cover, Origin, Recipe};
use crate::rng::Rng;
use crate::taxonomy::*;

/// Per-serving nutrition, rounded for display.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Macros {
    pub kcal: u32,
    pub protein: u32,
    pub carbs: u32,
    pub fat: u32,
    pub fiber: u32,
}

/// Everything the engine derives from a recipe's text: what kind of dish it
/// is, how it is cooked, whether it is vegan/vegetarian/omnivore, and an
/// ingredient-based macro estimate.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub dish_type: String,
    pub technique: String,
    pub diet_kind: String,
    pub vegan: bool,
    pub vegetarian: bool,
    pub pescatarian: bool,
    pub gluten_free: bool,
    pub dairy_free: bool,
    pub low_carb: bool,
    pub high_protein: bool,
    pub macros: Macros,
    pub key_ingredients: Vec<String>,
    pub difficulty: String,
    /// True when quantities were guessed from free text (uploads).
    pub estimated: bool,
}

impl Analysis {
    pub fn is_empty(&self) -> bool {
        self.dish_type.is_empty() && self.macros.kcal == 0
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadDraft {
    pub title: String,
    #[serde(default)]
    pub blurb: String,
    #[serde(default)]
    pub cuisine: String,
    #[serde(default)]
    pub servings: u32,
    #[serde(default)]
    pub time_min: u32,
    #[serde(default)]
    pub ingredients: Vec<String>,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default)]
    pub diet: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub hue: Option<u16>,
}

pub fn analyze(recipe: &Recipe) -> Analysis {
    analyze_parts(
        &recipe.title,
        &recipe.cuisine,
        recipe.servings,
        &recipe.ingredients,
        &recipe.steps,
        &recipe.diet,
    )
}

pub fn analyze_draft(draft: &UploadDraft) -> Analysis {
    let mut analysis = analyze_parts(
        &draft.title,
        &draft.cuisine,
        draft.servings.max(1),
        &draft.ingredients,
        &draft.steps,
        &draft.diet,
    );
    analysis.estimated = true;
    analysis
}

pub fn analyze_parts(
    title: &str,
    _cuisine: &str,
    servings: u32,
    ingredients: &[String],
    steps: &[String],
    declared_diet: &[String],
) -> Analysis {
    let servings = servings.max(1) as f32;
    let mut flags: u16 = 0;
    // Some real recipe records list only the brine/marinade in the ingredient
    // block and put the protein in the title ("Cider-Brined Turkey"). Scan the
    // title too so a vegan filter cannot serve that recipe.
    flags |= text_flags(title);
    let mut totals = Totals::default();
    let mut key: Vec<(f32, String)> = Vec::new();

    for line in ingredients {
        // Scan the raw line for animal/dairy/gluten words even when it also
        // contains a known taxonomy ingredient. A line like "can tuna in olive
        // oil" matches "olive oil" as the longest label; without this scan the
        // tuna would disappear from the diet classification.
        let line_flags = text_flags(line);
        flags |= line_flags;
        if let Some(ing) = match_ingredient(line) {
            flags |= ing.flags;
            let grams = match quantity(line) {
                Some(Quantity::Grams(g)) => g,
                Some(Quantity::Count(n)) => n * count_grams(ing.id),
                None => default_grams(ing),
            }
            .clamp(0.0, 4000.0);
            let nut = per_100(ing.id);
            totals.add(nut, grams);
            key.push((grams, ing.id.to_string()));
        } else {
            // Unknown free-text line: treat as a generic ingredient, scaled by
            // any gram figure we can find. When the words look like meat, fish
            // or dairy, use that nutrition profile instead of a generic one so
            // uploads do not report 5 g of protein for a pound of steak.
            if !is_ignorable(line) {
                let grams = match quantity(line) {
                    Some(Quantity::Grams(g)) => g.clamp(0.0, 2000.0),
                    Some(Quantity::Count(n)) => (n * 100.0).clamp(0.0, 2000.0),
                    None => 100.0,
                };
                totals.add(nutrition_for_flags(line_flags), grams);
            }
        }
    }

    // Explicit declarations can add a dietary restriction the text scan missed
    // (e.g. a cook marks a recipe gluten-free).
    let declared_gluten_free = declared_diet
        .iter()
        .any(|tag| tag == "gluten-free" || tag == "gluten free");
    let declared_dairy_free = declared_diet
        .iter()
        .any(|tag| tag == "dairy-free" || tag == "dairy free");

    let vegan = flags & (MEAT | FISH | DAIRY | EGG | HONEY) == 0;
    let vegetarian = flags & (MEAT | FISH) == 0;
    let pescatarian = flags & MEAT != 0 && flags & FISH != 0;
    let diet_kind = if vegan {
        "vegan"
    } else if vegetarian {
        "vegetarian"
    } else if pescatarian {
        "pescatarian"
    } else {
        "omnivore"
    }
    .to_string();

    let macros = totals.per_serving(servings);
    let gluten_free = (flags & GLUTEN) == 0 || declared_gluten_free;
    let dairy_free = (flags & DAIRY) == 0 || declared_dairy_free;
    let low_carb = macros.carbs <= 25;
    let high_protein = macros.protein >= 25;

    key.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let key_ingredients = key
        .into_iter()
        .map(|(_, id)| id)
        .fold(Vec::new(), |mut acc, id| {
            if !acc.contains(&id) && acc.len() < 7 {
                acc.push(id);
            }
            acc
        });

    let dish_type = infer_dish(title, ingredients, steps);
    let technique = infer_technique(title, ingredients, steps);

    Analysis {
        dish_type,
        technique,
        diet_kind,
        vegan,
        vegetarian,
        pescatarian,
        gluten_free,
        dairy_free,
        low_carb,
        high_protein,
        macros,
        key_ingredients,
        difficulty: difficulty(steps.len(), 0, servings as u32),
        estimated: false,
    }
}

fn difficulty(steps: usize, time_min: u32, _servings: u32) -> String {
    if steps >= 8 || time_min >= 60 {
        "project".to_string()
    } else if steps <= 4 && time_min > 0 && time_min <= 20 {
        "easy".to_string()
    } else {
        "medium".to_string()
    }
}

pub fn infer_dish(title: &str, ingredients: &[String], steps: &[String]) -> String {
    let mut best = ("other", 0.0f32);
    let title = title.to_lowercase();
    let body = format!(
        "{} {}",
        ingredients.join(" ").to_lowercase(),
        steps.join(" ").to_lowercase()
    );
    for (dish, cues) in DISH_CUES {
        let mut score = 0.0f32;
        for cue in *cues {
            if title.contains(cue) {
                score += 4.0;
            }
            if body.contains(cue) {
                score += 1.0;
            }
        }
        if score > best.1 {
            best = (dish, score);
        }
    }
    if best.1 == 0.0 {
        // No textual cue: fall back to the cooking signal.
        let technique = infer_technique(&title, ingredients, steps);
        return match technique.as_str() {
            "no-cook" => "salad",
            "slow-cook" => "stew",
            "sheet-pan" => "traybake",
            "baking" => "bake",
            "steaming" => "bowl",
            _ => "skillet",
        }
        .to_string();
    }
    best.0.to_string()
}

pub fn infer_technique(title: &str, ingredients: &[String], steps: &[String]) -> String {
    let text = format!(
        "{} {} {}",
        title,
        ingredients.join(" "),
        steps.join(" ")
    )
    .to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| text.contains(n));
    if has(&["ferment", "kimchi", "sauerkraut", "miso", "koji", "pickle"]) {
        "fermenting".to_string()
    } else if has(&["steam", "steamed"]) {
        "steaming".to_string()
    } else if has(&["grill", "grilled", "barbecue", "bbq", "char-grilled", "char grilled"]) {
        "grilling".to_string()
    } else if has(&["cake", "loaf", "pastry", "brownie", "cookie", "muffin", "tart", "pie", "baked"]) {
        "baking".to_string()
    } else if has(&["traybake", "tray bake", "sheet pan", "sheet-pan", "roasted", "roast "]) {
        "sheet-pan".to_string()
    } else if has(&["slow cook", "slow-cook", "simmer", "braise", "stew"]) {
        "slow-cook".to_string()
    } else if has(&[
        "skillet", "fry", "fried", "sauté", "saute", "sear", "stir-fry", "stir fry", "pan",
        "boil", "poach",
    ]) {
        "one-pan".to_string()
    } else if has(&["whisk", "toss", "chill", "assemble", "mix"]) {
        "no-cook".to_string()
    } else {
        "one-pan".to_string()
    }
}

const DISH_CUES: &[(&str, &[&str])] = &[
    ("salad", &["salad", "slaw", "tabbouleh"]),
    ("soup", &["soup", "broth", "bisque", "chowder"]),
    ("stew", &["stew", "braise", "casserole", "tagine"]),
    ("curry", &["curry", "masala", "korma", "tikka", "dal"]),
    (
        "pasta",
        &["pasta", "spaghetti", "penne", "linguine", "rigatoni", "lasagna", "macaroni"],
    ),
    ("noodles", &["noodle", "ramen", "soba", "udon", "pho", "pad thai"]),
    (
        "sandwich",
        &["sandwich", "toastie", "toast", "burger", "melt", "banh mi"],
    ),
    ("wrap", &["wrap", "burrito", "taco", "quesadilla", "fajita"]),
    ("bowl", &["bowl", "grain bowl", "poke", "buddha"]),
    (
        "traybake",
        &["traybake", "tray bake", "sheet pan", "sheet-pan", "roast", "roasted"],
    ),
    ("grill", &["grill", "grilled", "barbecue", "bbq", "charred"]),
    (
        "bake",
        &["bake", "baked", "cake", "loaf", "pie", "tart", "cookie", "brownie", "muffin"],
    ),
    (
        "skillet",
        &["skillet", "stir-fry", "stir fry", "hash", "frittata", "omelette", "scramble"],
    ),
];

pub fn dish_emoji(dish: &str) -> &'static str {
    match dish {
        "salad" => "🥗",
        "soup" => "🍲",
        "stew" => "🥘",
        "curry" => "🍛",
        "pasta" => "🍝",
        "noodles" => "🍜",
        "sandwich" => "🥪",
        "wrap" => "🌯",
        "bowl" => "🥣",
        "traybake" => "🍽️",
        "grill" => "♨️",
        "bake" => "🥖",
        "skillet" => "🍳",
        _ => "🍴",
    }
}

/// Build a shared recipe from a user's form submission.
pub fn build_upload(
    draft: &UploadDraft,
    author: &str,
    id: &str,
    seed: u64,
) -> Result<Recipe, String> {
    let title = draft.title.trim();
    if title.len() < 3 {
        return Err("Give the recipe a title (at least 3 characters).".to_string());
    }
    if title.len() > 120 {
        return Err("Title is too long (120 characters max).".to_string());
    }
    let ingredients: Vec<String> = draft
        .ingredients
        .iter()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();
    let steps: Vec<String> = draft
        .steps
        .iter()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();
    if ingredients.len() < 3 {
        return Err("Add at least 3 ingredients.".to_string());
    }
    if ingredients.len() > 60 {
        return Err("Too many ingredient lines (60 max).".to_string());
    }
    if steps.len() < 2 {
        return Err("Add at least 2 steps.".to_string());
    }
    if steps.len() > 40 {
        return Err("Too many steps (40 max).".to_string());
    }
    if ingredients.iter().any(|line| line.len() > 160) {
        return Err("An ingredient line is too long (160 characters max).".to_string());
    }
    if steps.iter().any(|line| line.len() > 600) {
        return Err("A step is too long (600 characters max).".to_string());
    }

    let servings = draft.servings.clamp(1, 12);
    let time_min = if draft.time_min == 0 {
        30
    } else {
        draft.time_min.clamp(5, 600)
    };
    let cuisine = if draft.cuisine.trim().is_empty() {
        "fusion".to_string()
    } else {
        draft.cuisine.trim().to_lowercase().replace(' ', "-")
    };

    let analysis = analyze_parts(
        title,
        &cuisine,
        servings,
        &ingredients,
        &steps,
        &draft.diet,
    );

    let mut diet: Vec<String> = Vec::new();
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

    let mut tags: Vec<String> = vec![cuisine.clone()];
    for tag in &diet {
        tags.push(tag.clone());
    }
    tags.push(analysis.technique.clone());
    tags.push(analysis.dish_type.clone());
    if time_min <= 20 {
        tags.push("quick".to_string());
    } else if time_min <= 40 {
        tags.push("weeknight".to_string());
    } else {
        tags.push("weekend".to_string());
    }
    for id in &analysis.key_ingredients {
        tags.push(id.clone());
    }
    for tag in &draft.tags {
        let tag = tag.trim();
        if !tag.is_empty() && ingredient(tag).is_some() {
            tags.push(tag.to_string());
        }
    }
    tags.sort();
    tags.dedup();

    let mut analysis = analysis;
    analysis.estimated = true;
    analysis.difficulty = difficulty(steps.len(), time_min, servings);

    let hue = draft
        .hue
        .map(|h| h % 360)
        .unwrap_or_else(|| cuisine_hue(&cuisine));
    let mut rng = Rng::new(seed ^ title.len() as u64);
    let cover = Cover {
        hue_a: hue,
        hue_b: (hue + 24 + rng.range(46) as u16) % 360,
        pattern: rng.range(18) as u8,
        glyph: dish_emoji(&analysis.dish_type).to_string(),
    };

    let blurb = if draft.blurb.trim().is_empty() {
        format!(
            "Shared by a Simmer cook: a {} {} ready in {} minutes.",
            analysis.difficulty, analysis.dish_type, time_min
        )
    } else {
        draft.blurb.trim().chars().take(240).collect()
    };

    Ok(Recipe {
        id: id.to_string(),
        title: title.to_string(),
        blurb,
        archetype: analysis.dish_type.clone(),
        cuisine,
        diet,
        time_min,
        servings,
        ingredients,
        steps,
        tags,
        origin: Origin::Uploaded,
        author: author.to_string(),
        based_on: Vec::new(),
        seed,
        cover,
        source: String::new(),
        source_url: String::new(),
        analysis,
    })
}

fn cuisine_hue(id: &str) -> u16 {
    cuisine(id).map(|c| c.hue).unwrap_or(140)
}

// ---------------------------------------------------------------------------
// Ingredient matching and quantities
// ---------------------------------------------------------------------------

fn match_ingredient(line: &str) -> Option<&'static Ingredient> {
    let lower = line.to_lowercase();
    INGREDIENTS
        .iter()
        .filter_map(|ing| {
            if ing.label.is_empty() {
                return None;
            }
            let label = ing.label.to_lowercase();
            // Prefer a full label match ("frozen peas") over an id substring
            // match ("...chickpeas" contains "peas"), then prefer the longest.
            if lower.contains(&label) {
                Some((1000 + label.len(), ing))
            } else if lower.contains(ing.id) {
                Some((ing.id.len(), ing))
            } else {
                None
            }
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, ing)| ing)
}

/// Public bridge used by the grounding layer to turn a free-text ingredient
/// line into the taxonomy id the generator reasons about.
pub fn ingredient_id_for_line(line: &str) -> Option<&'static str> {
    match_ingredient(line).map(|ing| ing.id)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Quantity {
    Grams(f32),
    Count(f32),
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .replace('½', " 0.5 ")
        .replace('⅓', " 0.33 ")
        .replace('⅔', " 0.66 ")
        .replace('¼', " 0.25 ")
        .replace('¾', " 0.75 ")
        .replace('×', " x ")
        .replace('–', "-")
        .replace('—', "-")
}

fn parse_num(token: &str) -> Option<f32> {
    let token = token.trim_matches(|c: char| c == '(' || c == ')' || c == ',');
    if let Some((a, b)) = token.split_once('/') {
        let a: f32 = a.parse().ok()?;
        let b: f32 = b.parse().ok()?;
        if b > 0.0 {
            return Some(a / b);
        }
    }
    let token = token.split('-').next().unwrap_or(token);
    token.parse::<f32>().ok().filter(|v| v.is_finite())
}

fn split_num_unit(token: &str) -> Option<(f32, &str)> {
    let idx = token
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '/')
        .unwrap_or(token.len());
    if idx == 0 || idx == token.len() {
        return None;
    }
    let num = parse_num(&token[..idx])?;
    let unit = &token[idx..];
    Some((num, unit))
}

fn unit_grams(unit: &str) -> Option<f32> {
    let unit = unit.trim_matches(|c: char| !c.is_alphabetic());
    Some(match unit {
        "g" | "gr" | "gram" | "grams" => 1.0,
        "kg" | "kilo" | "kilos" => 1000.0,
        "ml" | "millilitre" | "milliliter" | "milliliters" => 1.0,
        "l" | "litre" | "liter" | "liters" => 1000.0,
        "oz" | "ounce" | "ounces" => 28.35,
        "lb" | "lbs" | "pound" | "pounds" => 453.6,
        "quart" | "quarts" => 946.0,
        "pint" | "pints" => 473.0,
        "gallon" | "gallons" => 3785.0,
        "tbsp" | "tablespoon" | "tablespoons" => 15.0,
        "tsp" | "teaspoon" | "teaspoons" => 5.0,
        "cup" | "cups" => 200.0,
        "stick" | "sticks" => 113.0,
        "clove" | "cloves" => 3.0,
        "slice" | "slices" => 30.0,
        "head" | "heads" => 400.0,
        "handful" | "handfuls" => 30.0,
        "bunch" | "bunches" => 250.0,
        "sprig" | "sprigs" => 4.0,
        "stalk" | "stalks" => 30.0,
        "thumb" => 15.0,
        "pod" | "pods" => 1.0,
        "tin" | "tins" | "can" | "cans" => 400.0,
        "pinch" | "pinches" | "dash" | "dashes" => 1.0,
        "fillet" | "fillets" | "breast" | "breasts" | "thigh" | "thighs" => 150.0,
        _ => return None,
    })
}

fn quantity(text: &str) -> Option<Quantity> {
    let normalized = normalize(text);
    let tokens: Vec<&str> = normalized
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '(' || c == ')')
        .filter(|t| !t.is_empty())
        .collect();
    let mut bare: Option<f32> = None;
    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i];
        if let Some((num, unit)) = split_num_unit(token) {
            if let Some(g) = unit_grams(unit) {
                return Some(Quantity::Grams(num * g));
            }
        }
        if let Some(num) = parse_num(token) {
            // 2 x 150 g
            if i + 2 < tokens.len() && (tokens[i + 1] == "x" || tokens[i + 1] == "×") {
                if let Some(m) = parse_num(tokens[i + 2]) {
                    let unit = tokens.get(i + 3).copied().unwrap_or("");
                    if let Some(g) = unit_grams(unit) {
                        return Some(Quantity::Grams(num * m * g));
                    }
                }
            }
            if let Some(next) = tokens.get(i + 1) {
                if let Some(g) = unit_grams(next) {
                    return Some(Quantity::Grams(num * g));
                }
            }
            if bare.is_none() {
                bare = Some(num);
            }
        }
        i += 1;
    }
    bare.map(Quantity::Count)
}

fn default_grams(ing: &Ingredient) -> f32 {
    match quantity(ing.qty) {
        Some(Quantity::Grams(g)) => g,
        Some(Quantity::Count(n)) => n * count_grams(ing.id),
        None => count_grams(ing.id),
    }
}

fn count_grams(id: &str) -> f32 {
    match id {
        "chicken" => 500.0,
        "beef" | "pork" | "lamb" => 400.0,
        "bacon" => 120.0,
        "salmon" => 300.0,
        "shrimp" => 300.0,
        "whitefish" => 320.0,
        "tuna" => 240.0,
        "anchovy" => 20.0,
        "tofu" | "tempeh" => 280.0,
        "chickpeas" | "blackbeans" | "whitebeans" => 240.0,
        "lentils" | "blackeyed" => 200.0,
        "edamame" => 150.0,
        "peanuts" => 50.0,
        "paneer" => 250.0,
        "feta" => 150.0,
        "parmesan" => 40.0,
        "mozzarella" => 150.0,
        "cheddar" => 100.0,
        "yogurt" => 120.0,
        "butter" => 30.0,
        "cream" | "milk" | "oatmilk" => 120.0,
        "eggs" => 100.0,
        "honey" | "maple" => 20.0,
        "rice" | "brownrice" | "pasta" | "noodles" | "ricenoodles" => 200.0,
        "bread" => 120.0,
        "tortilla" => 160.0,
        "corntortilla" => 180.0,
        "couscous" | "polenta" | "quinoa" => 170.0,
        "potato" => 500.0,
        "sweetpotato" => 300.0,
        "cauliflower" => 600.0,
        "cauliflowerrice" => 250.0,
        "lettuce" => 200.0,
        "zoodles" => 250.0,
        "tomato" | "cherrytomato" => 150.0,
        "cucumber" => 200.0,
        "zucchini" => 250.0,
        "eggplant" => 300.0,
        "bellpepper" => 150.0,
        "broccoli" => 400.0,
        "spinach" | "kale" => 90.0,
        "cabbage" => 450.0,
        "collards" => 250.0,
        "bokchoy" => 300.0,
        "mushroom" => 300.0,
        "corn" | "peas" => 150.0,
        "avocado" => 150.0,
        "plantain" => 200.0,
        "onion" => 150.0,
        "scallion" => 40.0,
        "garlic" => 9.0,
        "ginger" => 15.0,
        "chili" => 20.0,
        "lime" | "lemon" => 70.0,
        "mango" => 200.0,
        "coconut" => 400.0,
        "oliveoil" => 28.0,
        "sesameoil" => 14.0,
        "soy" | "tamari" => 45.0,
        "fishsauce" => 30.0,
        "gochujang" => 50.0,
        "miso" => 35.0,
        "harissa" => 30.0,
        "tahini" | "peanutbutter" => 45.0,
        "tomatopaste" => 30.0,
        "stock" => 480.0,
        "sugar" => 4.0,
        _ => {
            if let Some(ing) = ingredient(id) {
                if ing.flags & VEG != 0 {
                    100.0
                } else {
                    20.0
                }
            } else {
                100.0
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Nutrition
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
struct Totals {
    kcal: f32,
    protein: f32,
    carbs: f32,
    fat: f32,
    fiber: f32,
}

impl Totals {
    fn add(&mut self, nut: Nut, grams: f32) {
        let f = grams / 100.0;
        self.kcal += nut.kcal * f;
        self.protein += nut.protein * f;
        self.carbs += nut.carbs * f;
        self.fat += nut.fat * f;
        self.fiber += nut.fiber * f;
    }

    fn per_serving(&self, servings: f32) -> Macros {
        Macros {
            kcal: (self.kcal / servings).round().max(0.0) as u32,
            protein: (self.protein / servings).round().max(0.0) as u32,
            carbs: (self.carbs / servings).round().max(0.0) as u32,
            fat: (self.fat / servings).round().max(0.0) as u32,
            fiber: (self.fiber / servings).round().max(0.0) as u32,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Nut {
    kcal: f32,
    protein: f32,
    carbs: f32,
    fat: f32,
    fiber: f32,
}

impl Nut {
    const fn new(kcal: f32, protein: f32, carbs: f32, fat: f32, fiber: f32) -> Self {
        Self {
            kcal,
            protein,
            carbs,
            fat,
            fiber,
        }
    }
}

/// Approximate nutrition per 100 g. Coarse on purpose: the prototype only
/// needs believable, consistent estimates, not a dietitian's database.
fn per_100(id: &str) -> Nut {
    match id {
        "oliveoil" | "sesameoil" => Nut::new(884.0, 0.0, 0.0, 100.0, 0.0),
        "butter" => Nut::new(717.0, 1.0, 0.0, 81.0, 0.0),
        "honey" | "maple" | "sugar" => Nut::new(304.0, 0.0, 82.0, 0.0, 0.0),
        "peanutbutter" => Nut::new(588.0, 25.0, 20.0, 50.0, 6.0),
        "tahini" => Nut::new(595.0, 17.0, 21.0, 54.0, 9.0),
        "peanuts" | "sesame" => Nut::new(570.0, 26.0, 16.0, 50.0, 8.0),
        "coconut" => Nut::new(197.0, 2.0, 3.0, 21.0, 2.0),
        "stock" => Nut::new(10.0, 1.0, 1.0, 0.0, 0.0),
        "bread" => Nut::new(260.0, 9.0, 49.0, 3.0, 3.0),
        "pasta" | "noodles" | "couscous" => Nut::new(350.0, 12.0, 71.0, 2.0, 3.0),
        "rice" | "brownrice" | "ricenoodles" => Nut::new(360.0, 7.0, 79.0, 1.0, 2.0),
        "quinoa" => Nut::new(368.0, 14.0, 64.0, 6.0, 7.0),
        "polenta" | "corn" => Nut::new(360.0, 8.0, 76.0, 2.0, 4.0),
        "potato" | "sweetpotato" | "plantain" => Nut::new(90.0, 2.0, 20.0, 0.0, 3.0),
        "tofu" => Nut::new(144.0, 15.0, 3.0, 8.0, 2.0),
        "tempeh" => Nut::new(192.0, 20.0, 8.0, 11.0, 3.0),
        "eggs" => Nut::new(155.0, 13.0, 1.0, 11.0, 0.0),
        "paneer" => Nut::new(296.0, 20.0, 3.0, 22.0, 0.0),
        "feta" => Nut::new(264.0, 14.0, 4.0, 21.0, 0.0),
        "parmesan" => Nut::new(392.0, 36.0, 3.0, 26.0, 0.0),
        "mozzarella" => Nut::new(280.0, 18.0, 3.0, 22.0, 0.0),
        "cheddar" => Nut::new(403.0, 25.0, 1.0, 33.0, 0.0),
        "yogurt" => Nut::new(97.0, 9.0, 4.0, 5.0, 0.0),
        "cream" => Nut::new(340.0, 2.0, 3.0, 36.0, 0.0),
        "milk" => Nut::new(61.0, 3.0, 5.0, 3.0, 0.0),
        "oatmilk" => Nut::new(47.0, 1.0, 7.0, 2.0, 1.0),
        "fishsauce" | "soy" | "tamari" | "miso" | "gochujang" | "harissa" => {
            Nut::new(70.0, 6.0, 9.0, 1.0, 1.0)
        }
        "avocado" => Nut::new(160.0, 2.0, 9.0, 15.0, 7.0),
        "kimchi" | "sauerkraut" => Nut::new(20.0, 1.0, 3.0, 0.0, 2.0),
        _ => {
            if let Some(ing) = ingredient(id) {
                nutrition_for_flags(ing.flags)
            } else {
                Nut::new(80.0, 4.0, 10.0, 3.0, 2.0)
            }
        }
    }
}

/// Coarse per-100g nutrition implied by ingredient flags. Used for taxonomy
/// ingredients without a hand-written row and for unrecognised upload lines.
fn nutrition_for_flags(flags: u16) -> Nut {
    if flags & MEAT != 0 {
        if flags & FISH != 0 {
            Nut::new(150.0, 21.0, 0.0, 7.0, 0.0)
        } else {
            Nut::new(200.0, 22.0, 0.0, 13.0, 0.0)
        }
    } else if flags & DAIRY != 0 {
        Nut::new(250.0, 12.0, 5.0, 20.0, 0.0)
    } else if flags & EGG != 0 {
        Nut::new(155.0, 13.0, 1.0, 11.0, 0.0)
    } else if flags & LEGUME != 0 {
        Nut::new(130.0, 8.0, 18.0, 2.0, 6.0)
    } else if flags & CARB != 0 {
        Nut::new(340.0, 9.0, 72.0, 2.0, 3.0)
    } else if flags & VEG != 0 {
        Nut::new(35.0, 2.0, 6.0, 0.4, 3.0)
    } else {
        Nut::new(45.0, 2.0, 8.0, 1.0, 2.0)
    }
}

/// Plant-based or lookalike phrases that contain an animal word, plus
/// plant-based phrases that contain a dairy word. They are stripped before the
/// scans so `coconut milk`, `peanut butter`, or `oyster mushrooms` are not
/// flagged as animal products.
const NON_ANIMAL_PHRASES: &[&str] = &[
    "coconut milk",
    "coconut cream",
    "coconut yogurt",
    "coconut butter",
    "almond milk",
    "almond cream",
    "almond yogurt",
    "almond butter",
    "almond cheese",
    "cashew milk",
    "cashew cream",
    "cashew yogurt",
    "cashew butter",
    "cashew cheese",
    "soy milk",
    "soy cream",
    "soy yogurt",
    "soy cheese",
    "oat milk",
    "oat cream",
    "oat yogurt",
    "rice milk",
    "hemp milk",
    "pea milk",
    "flax milk",
    "peanut butter",
    "cocoa butter",
    "apple butter",
    "sunflower butter",
    "shea butter",
    "cream of coconut",
    "cream of tartar",
    "butter bean",
    "butter beans",
    "butterbean",
    "butterbeans",
    "vegan cheese",
    "vegan butter",
    "nutritional yeast",
    "oyster mushroom",
    "oyster mushrooms",
    "lobster mushroom",
    "lobster mushrooms",
    "chicken of the woods",
    "crab apple",
    "crab apples",
    "scallop squash",
    "lamb's lettuce",
    "lamb lettuce",
    "duck sauce",
    "goat cheese",
    "goat milk",
    "buffalo mozzarella",
];

/// Whole-word (or plural) match. Avoids substring traps such as `ham` inside
/// `graham`, `egg` inside `eggplant`, `cod` inside `coconut`, or `eel` inside
/// `peeled`.
fn has_word(text: &str, words: &[&str]) -> bool {
    text.split(|c: char| !c.is_alphanumeric()).any(|token| {
        words.iter().any(|word| {
            if word.contains(' ') {
                // Multi-word phrases are handled by the caller via `has_phrase`.
                return false;
            }
            token == *word
                || token
                    .strip_suffix('s')
                    .map(|singular| singular == *word)
                    .unwrap_or(false)
        })
    })
}

fn has_phrase(text: &str, phrases: &[&str]) -> bool {
    phrases.iter().any(|phrase| text.contains(phrase))
}

fn text_flags(line: &str) -> u16 {
    let raw = normalize(line);
    let text = NON_ANIMAL_PHRASES
        .iter()
        .fold(raw, |acc, phrase| acc.replace(phrase, " "));
    let mut flags = 0;
    if has_word(
        &text,
        &[
            "chicken",
            "beef",
            "pork",
            "lamb",
            "bacon",
            "turkey",
            "sausage",
            "ham",
            "duck",
            "meat",
            "meatball",
            "meatloaf",
            "mince",
            "prosciutto",
            "salami",
            "chorizo",
            "steak",
            "veal",
            "venison",
            "rabbit",
            "quail",
            "pheasant",
            "boar",
            "bison",
            "elk",
            "deer",
            "rib",
            "brisket",
            "chuck",
            "sirloin",
            "tenderloin",
            "ribeye",
            "pancetta",
            "guanciale",
            "lardo",
            "mortadella",
            "capicola",
            "coppa",
            "soppressata",
            "pepperoni",
            "kielbasa",
            "bratwurst",
            "frankfurter",
            "oxtail",
            "liver",
            "pate",
            "terrine",
            "gelatin",
            "gelatine",
            "worcestershire",
        ],
    ) || has_phrase(&text, &["hot dog", "foie gras", "bone broth"])
    {
        flags |= MEAT;
    }
    if has_word(
        &text,
        &[
            "fish",
            "salmon",
            "shrimp",
            "prawn",
            "tuna",
            "anchovy",
            "anchovies",
            "cod",
            "trout",
            "sardine",
            "seafood",
            "shellfish",
            "crab",
            "crabmeat",
            "crabmeats",
            "squid",
            "calamari",
            "mackerel",
            "scallop",
            "clam",
            "mussel",
            "oyster",
            "lobster",
            "octopus",
            "cuttlefish",
            "tilapia",
            "halibut",
            "catfish",
            "bass",
            "snapper",
            "herring",
            "eel",
            "crawfish",
            "crayfish",
            "langoustine",
            "cockle",
            "whelk",
            "abalone",
            "swordfish",
            "whitefish",
            "monkfish",
            "flounder",
            "hake",
            "pollock",
            "turbot",
            "branzino",
            "perch",
            "pike",
            "smelt",
            "caviar",
            "roe",
        ],
    ) || has_phrase(&text, &["fish sauce", "fish stock", "oyster sauce"])
    {
        flags |= MEAT | FISH;
    }
    let dairy_text = &text;
    if has_word(
        dairy_text,
        &[
            "milk",
            "cheese",
            "butter",
            "cream",
            "yogurt",
            "yoghurt",
            "paneer",
            "feta",
            "parmesan",
            "mozzarella",
            "cheddar",
            "ghee",
            "gruyere",
            "pecorino",
            "ricotta",
            "halloumi",
            "brie",
            "camembert",
            "buttermilk",
            "mascarpone",
            "provolone",
            "fontina",
            "cotija",
            "queso",
        ],
    ) || has_phrase(dairy_text, &["creme fraiche", "crème fraîche", "sour cream", "half-and-half"])
    {
        flags |= DAIRY;
    }
    if has_word(
        &text,
        &[
            "egg",
            "yolk",
            "mayonnaise",
            "mayo",
            "aioli",
            "meringue",
            "albumen",
        ],
    ) || has_phrase(&text, &["egg white", "egg whites", "egg yolk", "egg yolks"])
    {
        flags |= EGG;
    }
    if has_word(&text, &["honey"]) || has_phrase(&text, &["honeycomb"]) {
        flags |= HONEY;
    }
    if has_word(
        &text,
        &[
            "wheat",
            "flour",
            "bread",
            "breadcrumb",
            "pasta",
            "noodle",
            "couscous",
            "barley",
            "rye",
            "panko",
            "cracker",
            "tortilla",
            "semolina",
            "orzo",
            "udon",
            "ramen",
            "farro",
            "bulgur",
            "spelt",
        ],
    ) || has_phrase(&text, &["soy sauce"])
    {
        flags |= GLUTEN;
    }
    flags
}

fn is_ignorable(line: &str) -> bool {
    let text = normalize(line);
    let words: Vec<&str> = text.split_whitespace().collect();
    !words.is_empty()
        && words.iter().all(|w| {
            matches!(
                w.trim_matches(|c: char| !c.is_alphabetic()),
                "salt" | "pepper" | "water" | "ice" | "to" | "taste" | "and" | "or" | "for"
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|l| l.to_string()).collect()
    }

    #[test]
    fn generated_shaped_recipe_gets_sensible_macros() {
        let a = analyze_parts(
            "Chicken & Cabbage Skillet with Coconut Milk",
            "filipino",
            2,
            &strings(&[
                "400 g chicken thighs",
                "½ head cabbage",
                "3 cloves garlic",
                "2 tbsp coconut milk",
                "1 tsp paprika",
                "2 tbsp olive oil",
            ]),
            &strings(&["Sear the chicken.", "Add cabbage and simmer."]),
            &[],
        );
        assert_eq!(a.diet_kind, "omnivore");
        assert!(a.macros.kcal > 300, "kcal was {}", a.macros.kcal);
        assert!(a.macros.protein > 25, "protein was {}", a.macros.protein);
        assert_eq!(a.dish_type, "skillet");
        assert!(!a.vegan);
    }

    #[test]
    fn upload_text_is_classified() {
        let a = analyze_parts(
            "Charred Broccoli & Chickpea Salad",
            "mediterranean",
            2,
            &strings(&[
                "1 head broccoli, 400 g",
                "1 tin chickpeas, drained",
                "2 tbsp olive oil",
                "1 lemon, juiced",
                "salt and pepper",
            ]),
            &strings(&[
                "Heat the oven to 220C and roast the broccoli for 20 minutes.",
                "Toss with chickpeas, lemon and olive oil.",
            ]),
            &[],
        );
        assert_eq!(a.diet_kind, "vegan");
        assert!(a.vegan && a.vegetarian && !a.pescatarian);
        assert_eq!(a.dish_type, "salad");
        assert_eq!(a.technique, "sheet-pan");
        assert!(a.macros.kcal > 150 && a.macros.kcal < 800);
    }

    #[test]
    fn steak_and_imperial_units_are_understood() {
        let a = analyze_parts(
            "Grilled Flank Steak",
            "korean",
            2,
            &strings(&[
                "1 lb flank steak",
                "2 tbsp soy sauce",
                "1 tbsp honey",
                "1 tbsp butter",
            ]),
            &strings(&["Grill the steak.", "Rest, then slice."]),
            &[],
        );
        assert_eq!(a.diet_kind, "omnivore");
        assert!(!a.vegan && !a.vegetarian);
        assert!(a.macros.kcal > 350, "kcal was {}", a.macros.kcal);
        assert!(a.macros.protein > 30, "protein was {}", a.macros.protein);
    }

    #[test]
    fn plant_milks_and_lookalikes_are_not_animal_products() {
        let a = analyze_parts(
            "Coconut Chickpea Curry",
            "indian",
            2,
            &strings(&[
                "1 tin chickpeas",
                "1 tin coconut milk",
                "2 tbsp peanut butter",
                "1 cup oyster mushrooms",
                "1 eggplant",
            ]),
            &strings(&["Simmer everything until thick."]),
            &[],
        );
        assert_eq!(a.diet_kind, "vegan");
        assert!(a.vegan && a.dairy_free);
    }

    #[test]
    fn fish_is_pescatarian_and_gluten_flags_work() {
        let a = analyze_parts(
            "Salmon Noodle Bowl",
            "japanese",
            2,
            &strings(&[
                "2 salmon fillets",
                "200 g wheat noodles",
                "2 tbsp soy sauce",
                "1 cucumber",
            ]),
            &strings(&["Cook the noodles and pan-sear the salmon."]),
            &[],
        );
        assert_eq!(a.diet_kind, "pescatarian");
        assert!(!a.vegetarian);
        assert!(!a.gluten_free);
        assert_eq!(a.dish_type, "noodles");
    }

    #[test]
    fn upload_builder_validates_and_derives() {
        let draft = UploadDraft {
            title: "Tomato & White Bean Stew".to_string(),
            blurb: String::new(),
            cuisine: "italian".to_string(),
            servings: 4,
            time_min: 35,
            ingredients: strings(&[
                "2 tins white beans",
                "1 tin tomatoes",
                "2 cloves garlic",
                "2 tbsp olive oil",
            ]),
            steps: strings(&["Soften the garlic.", "Add tomatoes and beans.", "Simmer 20 minutes."]),
            diet: Vec::new(),
            tags: Vec::new(),
            hue: Some(12),
        };
        let recipe = build_upload(&draft, "u-test", "up-test-1", 99).expect("valid upload");
        assert_eq!(recipe.origin, Origin::Uploaded);
        assert!(recipe.analysis.vegan);
        assert_eq!(recipe.analysis.dish_type, "stew");
        assert!(recipe.analysis.macros.kcal > 0);
        assert!(recipe.diet.iter().any(|d| d == "vegan"));
    }

    #[test]
    fn short_upload_is_rejected() {
        let draft = UploadDraft {
            title: "X".to_string(),
            blurb: String::new(),
            cuisine: String::new(),
            servings: 2,
            time_min: 20,
            ingredients: Vec::new(),
            steps: Vec::new(),
            diet: Vec::new(),
            tags: Vec::new(),
            hue: None,
        };
        assert!(build_upload(&draft, "u", "id", 1).is_err());
    }
}
