use serde::Serialize;

use crate::api_types::{FilterMeta, FilterOption, MacroBounds};

// ---------------------------------------------------------------------------
// Tag taxonomy
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct TagInfo {
    pub id: String,
    pub label: String,
    pub group: String,
    pub emoji: String,
}

pub struct TagDef {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub emoji: &'static str,
}

pub const CUISINE_DEFS: &[TagDef] = &[
    TagDef { id: "italian", label: "Italian", group: "cuisine", emoji: "🍝" },
    TagDef { id: "korean", label: "Korean", group: "cuisine", emoji: "🌶️" },
    TagDef { id: "japanese", label: "Japanese", group: "cuisine", emoji: "🍣" },
    TagDef { id: "mexican", label: "Mexican", group: "cuisine", emoji: "🌮" },
    TagDef { id: "indian", label: "Indian", group: "cuisine", emoji: "🍛" },
    TagDef { id: "thai", label: "Thai", group: "cuisine", emoji: "🥥" },
    TagDef { id: "mediterranean", label: "Mediterranean", group: "cuisine", emoji: "🫒" },
    TagDef { id: "ethiopian", label: "Ethiopian", group: "cuisine", emoji: "🫓" },
    TagDef { id: "chinese", label: "Chinese", group: "cuisine", emoji: "🥢" },
    TagDef { id: "french", label: "French", group: "cuisine", emoji: "🥐" },
    TagDef { id: "american", label: "American", group: "cuisine", emoji: "🍔" },
    TagDef { id: "westafrican", label: "West African", group: "cuisine", emoji: "🍲" },
    TagDef { id: "vietnamese", label: "Vietnamese", group: "cuisine", emoji: "🍜" },
    TagDef { id: "middleeastern", label: "Middle Eastern", group: "cuisine", emoji: "🧆" },
    TagDef { id: "peruvian", label: "Peruvian", group: "cuisine", emoji: "🥔" },
    TagDef { id: "nordic", label: "Nordic", group: "cuisine", emoji: "🐟" },
    TagDef { id: "caribbean", label: "Caribbean", group: "cuisine", emoji: "🌴" },
    TagDef { id: "filipino", label: "Filipino", group: "cuisine", emoji: "🍚" },
    TagDef { id: "fusion", label: "Fusion", group: "cuisine", emoji: "🍴" },
];

pub const DIET_DEFS: &[TagDef] = &[
    TagDef { id: "vegan", label: "Vegan", group: "diet", emoji: "🌱" },
    TagDef { id: "vegetarian", label: "Vegetarian", group: "diet", emoji: "🥕" },
    TagDef { id: "pescatarian", label: "Pescatarian", group: "diet", emoji: "🐟" },
    TagDef { id: "gluten-free", label: "Gluten free", group: "diet", emoji: "🌾" },
    TagDef { id: "dairy-free", label: "Dairy free", group: "diet", emoji: "🥛" },
    TagDef { id: "low-carb", label: "Low carb", group: "diet", emoji: "🥑" },
    TagDef { id: "high-protein", label: "High protein", group: "diet", emoji: "💪" },
];

pub const TECHNIQUE_DEFS: &[TagDef] = &[
    TagDef { id: "one-pan", label: "One pan", group: "technique", emoji: "🍳" },
    TagDef { id: "sheet-pan", label: "Sheet pan", group: "technique", emoji: "🔥" },
    TagDef { id: "no-cook", label: "No cook", group: "technique", emoji: "🧊" },
    TagDef { id: "slow-cook", label: "Slow cook", group: "technique", emoji: "⏳" },
    TagDef { id: "grilling", label: "Grilling", group: "technique", emoji: "♨️" },
    TagDef { id: "steaming", label: "Steaming", group: "technique", emoji: "💨" },
    TagDef { id: "baking", label: "Baking", group: "technique", emoji: "🥖" },
    TagDef { id: "fermenting", label: "Fermenting", group: "technique", emoji: "🫙" },
    TagDef { id: "meal-prep", label: "Meal prep", group: "technique", emoji: "🥡" },
];

pub const DISH_DEFS: &[TagDef] = &[
    TagDef { id: "skillet", label: "Skillet", group: "dish", emoji: "🍳" },
    TagDef { id: "bowl", label: "Bowl", group: "dish", emoji: "🥣" },
    TagDef { id: "traybake", label: "Traybake", group: "dish", emoji: "🍽️" },
    TagDef { id: "soup", label: "Soup", group: "dish", emoji: "🍲" },
    TagDef { id: "salad", label: "Salad", group: "dish", emoji: "🥗" },
    TagDef { id: "wrap", label: "Wrap", group: "dish", emoji: "🌯" },
    TagDef { id: "pasta", label: "Pasta", group: "dish", emoji: "🍝" },
    TagDef { id: "curry", label: "Curry", group: "dish", emoji: "🍛" },
    TagDef { id: "noodles", label: "Noodles", group: "dish", emoji: "🍜" },
    TagDef { id: "stew", label: "Stew", group: "dish", emoji: "🥘" },
    TagDef { id: "sandwich", label: "Sandwich", group: "dish", emoji: "🥪" },
    TagDef { id: "grill", label: "Grill", group: "dish", emoji: "♨️" },
    TagDef { id: "bake", label: "Bake", group: "dish", emoji: "🥖" },
    TagDef { id: "other", label: "Other", group: "dish", emoji: "🍴" },
];

pub fn dish_label(id: &str) -> &str {
    DISH_DEFS
        .iter()
        .find(|t| t.id == id)
        .map(|t| t.label)
        .unwrap_or(id)
}

pub fn technique_label(id: &str) -> &str {
    TECHNIQUE_DEFS
        .iter()
        .find(|t| t.id == id)
        .map(|t| t.label)
        .unwrap_or(id)
}

pub const TIME_DEFS: &[TagDef] = &[
    TagDef { id: "quick", label: "Under 20 min", group: "time", emoji: "⚡" },
    TagDef { id: "weeknight", label: "Weeknight", group: "time", emoji: "🌆" },
    TagDef { id: "weekend", label: "Weekend project", group: "time", emoji: "🗓️" },
];

pub const MOOD_DEFS: &[TagDef] = &[
    TagDef { id: "comfort", label: "Comfort", group: "mood", emoji: "🫂" },
    TagDef { id: "fresh", label: "Fresh", group: "mood", emoji: "🌿" },
    TagDef { id: "smoky", label: "Smoky", group: "mood", emoji: "🔥" },
    TagDef { id: "spicy", label: "Spicy", group: "mood", emoji: "🌶️" },
    TagDef { id: "tangy", label: "Tangy", group: "mood", emoji: "🍋" },
    TagDef { id: "sweet", label: "Sweet", group: "mood", emoji: "🍯" },
    TagDef { id: "umami", label: "Umami", group: "mood", emoji: "🥢" },
    TagDef { id: "cozy", label: "Cozy", group: "mood", emoji: "🧣" },
];

// ---------------------------------------------------------------------------
// Ingredients
// ---------------------------------------------------------------------------

pub const MEAT: u16 = 1 << 0;
pub const FISH: u16 = 1 << 1;
pub const DAIRY: u16 = 1 << 2;
pub const EGG: u16 = 1 << 3;
pub const GLUTEN: u16 = 1 << 4;
pub const CARB: u16 = 1 << 5;
pub const LEGUME: u16 = 1 << 6;
pub const VEG: u16 = 1 << 7;
pub const HONEY: u16 = 1 << 8;

pub struct Ingredient {
    pub id: &'static str,
    pub label: &'static str,
    pub qty: &'static str,
    pub emoji: &'static str,
    pub flags: u16,
}

pub const INGREDIENTS: &[Ingredient] = &[
    // proteins
    Ingredient { id: "chicken", label: "chicken thighs", qty: "400 g", emoji: "🍗", flags: MEAT },
    Ingredient { id: "beef", label: "beef strips", qty: "350 g", emoji: "🥩", flags: MEAT },
    Ingredient { id: "pork", label: "pork shoulder", qty: "400 g", emoji: "🥩", flags: MEAT },
    Ingredient { id: "lamb", label: "lamb mince", qty: "400 g", emoji: "🍖", flags: MEAT },
    Ingredient { id: "bacon", label: "smoked bacon", qty: "120 g", emoji: "🥓", flags: MEAT },
    Ingredient { id: "salmon", label: "salmon fillets", qty: "2 × 150 g", emoji: "🐟", flags: MEAT | FISH },
    Ingredient { id: "shrimp", label: "shrimp", qty: "300 g", emoji: "🍤", flags: MEAT | FISH },
    Ingredient { id: "whitefish", label: "white fish fillets", qty: "2 × 160 g", emoji: "🐟", flags: MEAT | FISH },
    Ingredient { id: "tuna", label: "tinned tuna", qty: "2 × 120 g", emoji: "🐟", flags: MEAT | FISH },
    Ingredient { id: "anchovy", label: "anchovy fillets", qty: "4", emoji: "🐟", flags: MEAT | FISH },
    Ingredient { id: "tofu", label: "firm tofu", qty: "300 g", emoji: "⬜", flags: 0 },
    Ingredient { id: "tempeh", label: "tempeh", qty: "250 g", emoji: "⬜", flags: 0 },
    Ingredient { id: "chickpeas", label: "chickpeas", qty: "1 × 400 g tin", emoji: "🫘", flags: LEGUME },
    Ingredient { id: "lentils", label: "red lentils", qty: "1 cup", emoji: "🫘", flags: LEGUME },
    Ingredient { id: "blackbeans", label: "black beans", qty: "1 × 400 g tin", emoji: "🫘", flags: LEGUME },
    Ingredient { id: "whitebeans", label: "white beans", qty: "1 × 400 g tin", emoji: "🫘", flags: LEGUME },
    Ingredient { id: "blackeyed", label: "black-eyed peas", qty: "1 cup", emoji: "🫘", flags: LEGUME },
    Ingredient { id: "edamame", label: "edamame", qty: "1 cup", emoji: "🫛", flags: LEGUME },
    Ingredient { id: "peanuts", label: "roasted peanuts", qty: "⅓ cup", emoji: "🥜", flags: LEGUME },
    Ingredient { id: "paneer", label: "paneer", qty: "250 g", emoji: "🧀", flags: DAIRY },
    Ingredient { id: "feta", label: "feta", qty: "150 g", emoji: "🧀", flags: DAIRY },
    Ingredient { id: "parmesan", label: "parmesan", qty: "40 g", emoji: "🧀", flags: DAIRY },
    Ingredient { id: "mozzarella", label: "mozzarella", qty: "150 g", emoji: "🧀", flags: DAIRY },
    Ingredient { id: "cheddar", label: "cheddar", qty: "100 g", emoji: "🧀", flags: DAIRY },
    Ingredient { id: "yogurt", label: "thick yogurt", qty: "½ cup", emoji: "🥛", flags: DAIRY },
    Ingredient { id: "butter", label: "butter", qty: "2 tbsp", emoji: "🧈", flags: DAIRY },
    Ingredient { id: "cream", label: "cream", qty: "½ cup", emoji: "🥛", flags: DAIRY },
    Ingredient { id: "milk", label: "whole milk", qty: "½ cup", emoji: "🥛", flags: DAIRY },
    Ingredient { id: "eggs", label: "eggs", qty: "2", emoji: "🥚", flags: EGG },
    Ingredient { id: "honey", label: "honey", qty: "1 tbsp", emoji: "🍯", flags: HONEY },
    // grains, bases, starches
    Ingredient { id: "rice", label: "jasmine rice", qty: "1 cup", emoji: "🍚", flags: CARB },
    Ingredient { id: "brownrice", label: "brown rice", qty: "1 cup", emoji: "🍚", flags: CARB },
    Ingredient { id: "pasta", label: "spaghetti", qty: "200 g", emoji: "🍝", flags: GLUTEN | CARB },
    Ingredient { id: "noodles", label: "wheat noodles", qty: "200 g", emoji: "🍜", flags: GLUTEN | CARB },
    Ingredient { id: "ricenoodles", label: "rice noodles", qty: "200 g", emoji: "🍜", flags: CARB },
    Ingredient { id: "bread", label: "sourdough", qty: "4 slices", emoji: "🍞", flags: GLUTEN | CARB },
    Ingredient { id: "tortilla", label: "flour tortillas", qty: "4", emoji: "🌮", flags: GLUTEN | CARB },
    Ingredient { id: "corntortilla", label: "corn tortillas", qty: "6", emoji: "🌮", flags: CARB },
    Ingredient { id: "couscous", label: "couscous", qty: "1 cup", emoji: "🌾", flags: GLUTEN | CARB },
    Ingredient { id: "polenta", label: "polenta", qty: "1 cup", emoji: "🌽", flags: CARB },
    Ingredient { id: "quinoa", label: "quinoa", qty: "1 cup", emoji: "🌾", flags: CARB },
    Ingredient { id: "potato", label: "potatoes", qty: "500 g", emoji: "🥔", flags: CARB },
    Ingredient { id: "sweetpotato", label: "sweet potato", qty: "2", emoji: "🍠", flags: CARB },
    Ingredient { id: "cauliflower", label: "cauliflower", qty: "1 head", emoji: "🥦", flags: VEG },
    Ingredient { id: "cauliflowerrice", label: "cauliflower rice", qty: "2 cups", emoji: "🥦", flags: VEG },
    Ingredient { id: "lettuce", label: "little gem lettuce", qty: "2 heads", emoji: "🥬", flags: VEG },
    Ingredient { id: "zoodles", label: "zucchini noodles", qty: "2 cups", emoji: "🥒", flags: VEG },
    Ingredient { id: "oatmilk", label: "oat milk", qty: "1 cup", emoji: "🥛", flags: 0 },
    // vegetables, fruit, herbs
    Ingredient { id: "tomato", label: "tomatoes", qty: "3", emoji: "🍅", flags: VEG },
    Ingredient { id: "cherrytomato", label: "cherry tomatoes", qty: "1 cup", emoji: "🍅", flags: VEG },
    Ingredient { id: "cucumber", label: "cucumber", qty: "1", emoji: "🥒", flags: VEG },
    Ingredient { id: "zucchini", label: "zucchini", qty: "2", emoji: "🥒", flags: VEG },
    Ingredient { id: "eggplant", label: "eggplant", qty: "1", emoji: "🍆", flags: VEG },
    Ingredient { id: "bellpepper", label: "bell pepper", qty: "1", emoji: "🫑", flags: VEG },
    Ingredient { id: "broccoli", label: "broccoli", qty: "1 head", emoji: "🥦", flags: VEG },
    Ingredient { id: "spinach", label: "baby spinach", qty: "3 cups", emoji: "🥬", flags: VEG },
    Ingredient { id: "kale", label: "kale", qty: "3 cups", emoji: "🥬", flags: VEG },
    Ingredient { id: "cabbage", label: "cabbage", qty: "½ head", emoji: "🥬", flags: VEG },
    Ingredient { id: "collards", label: "collard greens", qty: "1 bunch", emoji: "🥬", flags: VEG },
    Ingredient { id: "bokchoy", label: "bok choy", qty: "3 heads", emoji: "🥬", flags: VEG },
    Ingredient { id: "mushroom", label: "mushrooms", qty: "300 g", emoji: "🍄", flags: VEG },
    Ingredient { id: "corn", label: "corn kernels", qty: "1 cup", emoji: "🌽", flags: CARB | VEG },
    Ingredient { id: "peas", label: "frozen peas", qty: "1 cup", emoji: "🫛", flags: VEG },
    Ingredient { id: "avocado", label: "avocado", qty: "1", emoji: "🥑", flags: VEG },
    Ingredient { id: "plantain", label: "ripe plantain", qty: "1", emoji: "🍌", flags: CARB },
    Ingredient { id: "onion", label: "onion", qty: "1", emoji: "🧅", flags: VEG },
    Ingredient { id: "scallion", label: "scallions", qty: "4", emoji: "🧅", flags: VEG },
    Ingredient { id: "garlic", label: "garlic", qty: "3 cloves", emoji: "🧄", flags: VEG },
    Ingredient { id: "ginger", label: "ginger", qty: "1 tbsp", emoji: "🫚", flags: VEG },
    Ingredient { id: "chili", label: "red chili", qty: "2", emoji: "🌶️", flags: VEG },
    Ingredient { id: "lime", label: "lime", qty: "1", emoji: "🍋", flags: VEG },
    Ingredient { id: "lemon", label: "lemon", qty: "1", emoji: "🍋", flags: VEG },
    Ingredient { id: "mango", label: "mango", qty: "1", emoji: "🥭", flags: VEG },
    Ingredient { id: "coconut", label: "coconut milk", qty: "1 × 400 ml tin", emoji: "🥥", flags: 0 },
    Ingredient { id: "basil", label: "basil", qty: "1 handful", emoji: "🌿", flags: VEG },
    Ingredient { id: "cilantro", label: "cilantro", qty: "1 handful", emoji: "🌿", flags: VEG },
    Ingredient { id: "mint", label: "mint", qty: "1 handful", emoji: "🌿", flags: VEG },
    Ingredient { id: "dill", label: "dill", qty: "1 handful", emoji: "🌿", flags: VEG },
    Ingredient { id: "parsley", label: "parsley", qty: "1 handful", emoji: "🌿", flags: VEG },
    Ingredient { id: "thyme", label: "thyme", qty: "4 sprigs", emoji: "🌿", flags: VEG },
    Ingredient { id: "oregano", label: "oregano", qty: "1 tsp", emoji: "🌿", flags: VEG },
    Ingredient { id: "kimchi", label: "kimchi", qty: "1 cup", emoji: "🥬", flags: VEG },
    Ingredient { id: "sauerkraut", label: "sauerkraut", qty: "1 cup", emoji: "🥬", flags: VEG },
    Ingredient { id: "sesame", label: "toasted sesame seeds", qty: "2 tbsp", emoji: "🫘", flags: 0 },
    // pantry
    Ingredient { id: "oliveoil", label: "olive oil", qty: "2 tbsp", emoji: "🫒", flags: 0 },
    Ingredient { id: "sesameoil", label: "toasted sesame oil", qty: "1 tbsp", emoji: "🫗", flags: 0 },
    Ingredient { id: "soy", label: "soy sauce", qty: "3 tbsp", emoji: "🫗", flags: GLUTEN },
    Ingredient { id: "tamari", label: "tamari", qty: "3 tbsp", emoji: "🫗", flags: 0 },
    Ingredient { id: "fishsauce", label: "fish sauce", qty: "2 tbsp", emoji: "🐟", flags: MEAT | FISH },
    Ingredient { id: "gochujang", label: "gochujang", qty: "3 tbsp", emoji: "🌶️", flags: GLUTEN },
    Ingredient { id: "miso", label: "white miso", qty: "2 tbsp", emoji: "🫘", flags: GLUTEN },
    Ingredient { id: "harissa", label: "harissa", qty: "2 tbsp", emoji: "🌶️", flags: 0 },
    Ingredient { id: "tahini", label: "tahini", qty: "3 tbsp", emoji: "🫘", flags: 0 },
    Ingredient { id: "peanutbutter", label: "peanut butter", qty: "3 tbsp", emoji: "🥜", flags: LEGUME },
    Ingredient { id: "tomatopaste", label: "tomato paste", qty: "2 tbsp", emoji: "🍅", flags: VEG },
    Ingredient { id: "stock", label: "vegetable stock", qty: "2 cups", emoji: "🍲", flags: 0 },
    Ingredient { id: "sugar", label: "sugar", qty: "1 tsp", emoji: "🧂", flags: 0 },
    Ingredient { id: "maple", label: "maple syrup", qty: "2 tbsp", emoji: "🍁", flags: 0 },
    // spices
    Ingredient { id: "cumin", label: "ground cumin", qty: "1 tsp", emoji: "🟤", flags: 0 },
    Ingredient { id: "paprika", label: "smoked paprika", qty: "1 tsp", emoji: "🔴", flags: 0 },
    Ingredient { id: "turmeric", label: "turmeric", qty: "1 tsp", emoji: "🟡", flags: 0 },
    Ingredient { id: "sumac", label: "sumac", qty: "1 tsp", emoji: "🟥", flags: 0 },
    Ingredient { id: "garam", label: "garam masala", qty: "1 tbsp", emoji: "🟤", flags: 0 },
    Ingredient { id: "berbere", label: "berbere", qty: "2 tbsp", emoji: "🌶️", flags: 0 },
    Ingredient { id: "zaatar", label: "za'atar", qty: "1 tbsp", emoji: "🌿", flags: 0 },
    Ingredient { id: "fivespice", label: "five-spice", qty: "1 tsp", emoji: "🟤", flags: 0 },
    Ingredient { id: "chiliflakes", label: "chili flakes", qty: "1 tsp", emoji: "🌶️", flags: 0 },
    Ingredient { id: "coriander", label: "ground coriander", qty: "1 tsp", emoji: "🟢", flags: 0 },
    Ingredient { id: "cinnamon", label: "cinnamon", qty: "½ tsp", emoji: "🟤", flags: 0 },
    Ingredient { id: "cardamom", label: "cardamom", qty: "4 pods", emoji: "🟢", flags: 0 },
    Ingredient { id: "curryleaves", label: "curry leaves", qty: "1 sprig", emoji: "🌿", flags: VEG },
    Ingredient { id: "lemongrass", label: "lemongrass", qty: "1 stalk", emoji: "🌿", flags: VEG },
    Ingredient { id: "galangal", label: "galangal", qty: "1 thumb", emoji: "🫚", flags: VEG },
];

pub fn ingredient(id: &str) -> Option<&'static Ingredient> {
    INGREDIENTS.iter().find(|i| i.id == id)
}

pub fn ingredient_label<'a>(id: &'a str) -> &'a str {
    ingredient(id).map(|i| i.label).unwrap_or(id)
}

// ---------------------------------------------------------------------------
// Cuisine profiles
// ---------------------------------------------------------------------------

pub struct CuisineProfile {
    pub id: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub hue: u16,
    pub proteins: &'static [&'static str],
    pub veggies: &'static [&'static str],
    pub bases: &'static [&'static str],
    pub aromas: &'static [&'static str],
    pub sauces: &'static [&'static str],
    pub spices: &'static [&'static str],
    pub finishes: &'static [&'static str],
    pub acids: &'static [&'static str],
}

pub const CUISINES: &[CuisineProfile] = &[
    CuisineProfile {
        id: "italian", label: "Italian", emoji: "🍝", hue: 8,
        proteins: &["chicken", "beef", "whitebeans", "lentils", "salmon", "eggs", "mozzarella"],
        veggies: &["tomato", "zucchini", "spinach", "eggplant", "mushroom", "cherrytomato"],
        bases: &["pasta", "polenta", "rice", "bread"],
        aromas: &["garlic", "onion", "basil", "oregano"],
        sauces: &["tomatopaste", "tomato", "cream", "oliveoil"],
        spices: &["paprika", "chiliflakes", "oregano"],
        finishes: &["parmesan", "basil", "oliveoil"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "korean", label: "Korean", emoji: "🌶️", hue: 350,
        proteins: &["tofu", "pork", "beef", "chicken", "shrimp", "eggs"],
        veggies: &["kimchi", "cabbage", "bokchoy", "mushroom", "scallion", "zucchini"],
        bases: &["rice", "noodles", "ricenoodles", "lettuce"],
        aromas: &["garlic", "ginger", "scallion", "onion"],
        sauces: &["gochujang", "soy", "sesameoil", "tamari"],
        spices: &["chiliflakes", "sesame"],
        finishes: &["sesame", "scallion", "kimchi"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "japanese", label: "Japanese", emoji: "🍣", hue: 205,
        proteins: &["salmon", "tofu", "chicken", "shrimp", "eggs", "tuna"],
        veggies: &["bokchoy", "mushroom", "cabbage", "cucumber", "edamame"],
        bases: &["rice", "noodles", "ricenoodles"],
        aromas: &["ginger", "scallion", "garlic", "miso"],
        sauces: &["miso", "soy", "tamari", "sesameoil"],
        spices: &["fivespice", "chiliflakes"],
        finishes: &["scallion", "sesame", "sesameoil"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "mexican", label: "Mexican", emoji: "🌮", hue: 25,
        proteins: &["blackbeans", "chicken", "beef", "pork", "shrimp", "eggs", "cheddar"],
        veggies: &["corn", "tomato", "bellpepper", "avocado", "zucchini", "cabbage", "cherrytomato"],
        bases: &["tortilla", "corntortilla", "rice", "lettuce"],
        aromas: &["onion", "garlic", "cilantro", "lime"],
        sauces: &["tomato", "yogurt", "oliveoil", "tomatopaste"],
        spices: &["cumin", "paprika", "chiliflakes", "oregano"],
        finishes: &["cilantro", "lime", "avocado", "cheddar"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "indian", label: "Indian", emoji: "🍛", hue: 35,
        proteins: &["lentils", "chickpeas", "paneer", "chicken", "lamb", "yogurt", "eggs"],
        veggies: &["cauliflower", "spinach", "tomato", "eggplant", "peas", "potato"],
        bases: &["rice", "quinoa", "bread", "cauliflowerrice"],
        aromas: &["onion", "garlic", "ginger", "cilantro"],
        sauces: &["tomato", "yogurt", "cream", "coconut"],
        spices: &["garam", "turmeric", "cumin", "coriander", "cardamom"],
        finishes: &["cilantro", "yogurt", "lemon"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "thai", label: "Thai", emoji: "🥥", hue: 45,
        proteins: &["tofu", "shrimp", "chicken", "whitefish", "eggs"],
        veggies: &["bellpepper", "zucchini", "cabbage", "mushroom", "edamame", "cherrytomato"],
        bases: &["ricenoodles", "rice", "cauliflowerrice"],
        aromas: &["lemongrass", "galangal", "garlic", "onion", "cilantro"],
        sauces: &["coconut", "fishsauce", "tamari", "lime"],
        spices: &["chiliflakes", "coriander", "curryleaves"],
        finishes: &["basil", "lime", "peanuts", "cilantro"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "mediterranean", label: "Mediterranean", emoji: "🫒", hue: 95,
        proteins: &["chickpeas", "lamb", "chicken", "whitefish", "feta", "lentils", "eggs"],
        veggies: &["cucumber", "tomato", "eggplant", "zucchini", "bellpepper", "spinach", "cherrytomato"],
        bases: &["quinoa", "rice", "bread", "couscous", "lettuce"],
        aromas: &["garlic", "lemon", "oregano", "parsley", "mint"],
        sauces: &["oliveoil", "tahini", "yogurt"],
        spices: &["sumac", "cumin", "paprika", "zaatar"],
        finishes: &["feta", "parsley", "lemon", "oliveoil"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "ethiopian", label: "Ethiopian", emoji: "🫓", hue: 15,
        proteins: &["lentils", "chickpeas", "beef", "chicken", "collards", "eggs"],
        veggies: &["cabbage", "collards", "onion", "tomato", "potato"],
        bases: &["rice", "quinoa", "cauliflowerrice", "bread"],
        aromas: &["onion", "garlic", "ginger"],
        sauces: &["tomato", "butter", "oliveoil", "tomatopaste"],
        spices: &["berbere", "cumin", "cardamom", "chiliflakes"],
        finishes: &["cilantro", "lemon", "yogurt"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "chinese", label: "Chinese", emoji: "🥢", hue: 0,
        proteins: &["tofu", "chicken", "beef", "shrimp", "eggs", "pork"],
        veggies: &["bokchoy", "cabbage", "broccoli", "mushroom", "bellpepper", "scallion"],
        bases: &["rice", "noodles", "cauliflowerrice"],
        aromas: &["garlic", "ginger", "scallion"],
        sauces: &["soy", "tamari", "sesameoil", "tomatopaste"],
        spices: &["fivespice", "chiliflakes"],
        finishes: &["scallion", "sesame", "cilantro"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "french", label: "French", emoji: "🥐", hue: 40,
        proteins: &["chicken", "whitefish", "beef", "eggs", "cheddar", "lentils"],
        veggies: &["potato", "mushroom", "spinach", "zucchini", "tomato"],
        bases: &["bread", "potato", "rice", "lentils"],
        aromas: &["garlic", "onion", "thyme", "parsley"],
        sauces: &["butter", "cream", "oliveoil"],
        spices: &["thyme", "paprika"],
        finishes: &["parsley", "parmesan", "butter"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "american", label: "American", emoji: "🍔", hue: 210,
        proteins: &["beef", "chicken", "blackbeans", "cheddar", "eggs", "pork"],
        veggies: &["corn", "potato", "tomato", "cabbage", "bellpepper"],
        bases: &["bread", "potato", "rice", "tortilla"],
        aromas: &["onion", "garlic", "scallion"],
        sauces: &["tomato", "cheddar", "yogurt", "tomatopaste"],
        spices: &["paprika", "cumin", "chiliflakes"],
        finishes: &["cheddar", "scallion", "cilantro"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "westafrican", label: "West African", emoji: "🍲", hue: 20,
        proteins: &["blackeyed", "peanuts", "chicken", "beef", "whitefish", "eggs"],
        veggies: &["tomato", "cabbage", "plantain", "spinach", "bellpepper"],
        bases: &["rice", "quinoa", "sweetpotato"],
        aromas: &["onion", "garlic", "ginger", "chili"],
        sauces: &["tomato", "peanutbutter", "coconut", "tomatopaste"],
        spices: &["paprika", "chiliflakes", "cumin"],
        finishes: &["peanuts", "cilantro", "lime"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "vietnamese", label: "Vietnamese", emoji: "🍜", hue: 150,
        proteins: &["tofu", "shrimp", "chicken", "whitefish", "eggs"],
        veggies: &["cucumber", "cabbage", "mushroom", "bellpepper", "mint", "scallion"],
        bases: &["ricenoodles", "rice", "lettuce"],
        aromas: &["ginger", "garlic", "scallion", "mint"],
        sauces: &["fishsauce", "lime", "tamari", "sesameoil"],
        spices: &["coriander", "chiliflakes"],
        finishes: &["mint", "cilantro", "peanuts", "lime"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "middleeastern", label: "Middle Eastern", emoji: "🧆", hue: 30,
        proteins: &["chickpeas", "lamb", "chicken", "feta", "lentils", "eggs"],
        veggies: &["eggplant", "tomato", "cucumber", "bellpepper", "zucchini", "parsley"],
        bases: &["couscous", "quinoa", "bread", "rice"],
        aromas: &["garlic", "lemon", "parsley", "mint"],
        sauces: &["tahini", "yogurt", "oliveoil"],
        spices: &["sumac", "cumin", "zaatar", "paprika"],
        finishes: &["parsley", "feta", "lemon", "mint"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "peruvian", label: "Peruvian", emoji: "🥔", hue: 280,
        proteins: &["chicken", "whitefish", "blackbeans", "beef", "eggs"],
        veggies: &["sweetpotato", "corn", "tomato", "bellpepper", "avocado"],
        bases: &["quinoa", "rice", "potato", "lettuce"],
        aromas: &["garlic", "lime", "cilantro", "chili"],
        sauces: &["oliveoil", "yogurt", "lime", "tomatopaste"],
        spices: &["cumin", "paprika", "chiliflakes"],
        finishes: &["cilantro", "lime", "avocado"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "nordic", label: "Nordic", emoji: "🐟", hue: 190,
        proteins: &["salmon", "whitefish", "eggs", "chicken", "lentils"],
        veggies: &["potato", "cabbage", "cucumber", "spinach", "dill"],
        bases: &["bread", "potato", "quinoa", "rice"],
        aromas: &["dill", "garlic", "lemon", "parsley"],
        sauces: &["yogurt", "butter", "oliveoil"],
        spices: &["dill", "paprika"],
        finishes: &["dill", "lemon", "yogurt"],
        acids: &["lemon"],
    },
    CuisineProfile {
        id: "caribbean", label: "Caribbean", emoji: "🌴", hue: 170,
        proteins: &["blackbeans", "chicken", "whitefish", "shrimp", "pork", "eggs"],
        veggies: &["plantain", "corn", "cabbage", "bellpepper", "tomato"],
        bases: &["rice", "sweetpotato", "quinoa"],
        aromas: &["garlic", "scallion", "ginger", "chili"],
        sauces: &["coconut", "lime", "tomato"],
        spices: &["paprika", "cumin", "chiliflakes", "cinnamon"],
        finishes: &["cilantro", "lime", "coconut"],
        acids: &["lime"],
    },
    CuisineProfile {
        id: "filipino", label: "Filipino", emoji: "🍚", hue: 120,
        proteins: &["chicken", "pork", "whitefish", "shrimp", "eggs", "tofu"],
        veggies: &["cabbage", "eggplant", "tomato", "bokchoy", "corn"],
        bases: &["rice", "noodles", "cauliflowerrice"],
        aromas: &["garlic", "onion", "ginger", "lime"],
        sauces: &["soy", "tamari", "coconut", "lime"],
        spices: &["paprika", "chiliflakes"],
        finishes: &["scallion", "lime", "cilantro"],
        acids: &["lime"],
    },
];

pub fn cuisine(id: &str) -> Option<&'static CuisineProfile> {
    CUISINES.iter().find(|c| c.id == id)
}

pub fn cuisine_label<'a>(id: &'a str) -> &'a str {
    cuisine(id).map(|c| c.label).unwrap_or(id)
}

// ---------------------------------------------------------------------------
// Archetypes
// ---------------------------------------------------------------------------

pub struct ArchetypeProfile {
    pub id: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub uses_base: bool,
    pub time_delta: i32,
    pub base_weight: f32,
}

pub const ARCHETYPES: &[ArchetypeProfile] = &[
    ArchetypeProfile { id: "skillet", label: "skillet", emoji: "🍳", uses_base: false, time_delta: 0, base_weight: 1.0 },
    ArchetypeProfile { id: "bowl", label: "bowl", emoji: "🥣", uses_base: true, time_delta: 0, base_weight: 0.9 },
    ArchetypeProfile { id: "traybake", label: "traybake", emoji: "🍽️", uses_base: false, time_delta: 10, base_weight: 0.8 },
    ArchetypeProfile { id: "soup", label: "soup", emoji: "🍲", uses_base: false, time_delta: 8, base_weight: 0.7 },
    ArchetypeProfile { id: "salad", label: "salad", emoji: "🥗", uses_base: false, time_delta: -6, base_weight: 0.6 },
    ArchetypeProfile { id: "wrap", label: "wrap", emoji: "🌯", uses_base: true, time_delta: -8, base_weight: 0.6 },
    ArchetypeProfile { id: "pasta", label: "pasta", emoji: "🍝", uses_base: true, time_delta: 0, base_weight: 0.7 },
    ArchetypeProfile { id: "curry", label: "curry", emoji: "🍛", uses_base: true, time_delta: 10, base_weight: 0.7 },
    ArchetypeProfile { id: "noodles", label: "noodles", emoji: "🍜", uses_base: true, time_delta: 0, base_weight: 0.7 },
    ArchetypeProfile { id: "stew", label: "stew", emoji: "🥘", uses_base: false, time_delta: 20, base_weight: 0.5 },
    ArchetypeProfile { id: "sandwich", label: "sandwich", emoji: "🥪", uses_base: true, time_delta: -8, base_weight: 0.5 },
    ArchetypeProfile { id: "grill", label: "grill", emoji: "♨️", uses_base: false, time_delta: 4, base_weight: 0.5 },
    ArchetypeProfile { id: "bake", label: "bake", emoji: "🥖", uses_base: false, time_delta: 14, base_weight: 0.4 },
];

pub fn archetype(id: &str) -> Option<&'static ArchetypeProfile> {
    ARCHETYPES.iter().find(|a| a.id == id)
}

pub fn arch_affinity(cuisine_id: &str, arch_id: &str) -> f32 {
    match (cuisine_id, arch_id) {
        ("italian", "pasta") => 2.4,
        ("italian", "skillet") => 1.2,
        ("italian", "bowl") => 0.9,
        ("italian", "salad") => 0.8,
        ("korean", "bowl") => 2.0,
        ("korean", "skillet") => 1.6,
        ("korean", "noodles") => 1.3,
        ("korean", "wrap") => 1.1,
        ("japanese", "bowl") => 2.0,
        ("japanese", "noodles") => 1.8,
        ("japanese", "soup") => 1.4,
        ("japanese", "salad") => 0.9,
        ("mexican", "wrap") => 2.2,
        ("mexican", "bowl") => 1.7,
        ("mexican", "traybake") => 1.4,
        ("mexican", "salad") => 1.1,
        ("indian", "curry") => 2.6,
        ("indian", "bowl") => 1.3,
        ("indian", "soup") => 1.1,
        ("indian", "traybake") => 0.9,
        ("thai", "curry") => 2.4,
        ("thai", "noodles") => 1.9,
        ("thai", "soup") => 1.5,
        ("thai", "salad") => 1.2,
        ("mediterranean", "bowl") => 2.0,
        ("mediterranean", "salad") => 1.9,
        ("mediterranean", "wrap") => 1.4,
        ("mediterranean", "traybake") => 1.2,
        ("ethiopian", "stew") => 2.6,
        ("ethiopian", "bowl") => 1.8,
        ("ethiopian", "skillet") => 1.2,
        ("chinese", "noodles") => 2.2,
        ("chinese", "skillet") => 1.8,
        ("chinese", "bowl") => 1.3,
        ("french", "skillet") => 1.8,
        ("french", "traybake") => 1.4,
        ("french", "sandwich") => 1.1,
        ("american", "sandwich") => 1.8,
        ("american", "traybake") => 1.7,
        ("american", "wrap") => 1.4,
        ("westafrican", "stew") => 2.5,
        ("westafrican", "bowl") => 1.5,
        ("vietnamese", "noodles") => 2.4,
        ("vietnamese", "salad") => 1.8,
        ("vietnamese", "wrap") => 1.3,
        ("middleeastern", "bowl") => 2.2,
        ("middleeastern", "wrap") => 1.8,
        ("middleeastern", "salad") => 1.5,
        ("peruvian", "bowl") => 2.0,
        ("peruvian", "salad") => 1.6,
        ("peruvian", "traybake") => 1.2,
        ("nordic", "salad") => 1.8,
        ("nordic", "bowl") => 1.6,
        ("nordic", "soup") => 1.3,
        ("caribbean", "stew") => 2.2,
        ("caribbean", "traybake") => 1.7,
        ("caribbean", "bowl") => 1.4,
        ("filipino", "skillet") => 2.0,
        ("filipino", "bowl") => 1.7,
        ("filipino", "noodles") => 1.3,
        ("filipino", "stew") => 1.2,
        _ => {
            let a = archetype(arch_id).map(|a| a.base_weight).unwrap_or(0.5);
            a
        }
    }
}

// ---------------------------------------------------------------------------
// Taxonomy assembly
// ---------------------------------------------------------------------------

pub fn build_tags() -> Vec<TagInfo> {
    let mut out: Vec<TagInfo> = Vec::new();
    let mut push = |id: &str, label: &str, group: &str, emoji: &str| {
        if out.iter().any(|t| t.id == id) {
            return;
        }
        out.push(TagInfo {
            id: id.to_string(),
            label: label.to_string(),
            group: group.to_string(),
            emoji: emoji.to_string(),
        });
    };
    for t in CUISINE_DEFS {
        push(t.id, t.label, t.group, t.emoji);
    }
    for t in DIET_DEFS {
        push(t.id, t.label, t.group, t.emoji);
    }
    for i in INGREDIENTS {
        let emoji = i.emoji;
        push(i.id, i.label, "ingredient", emoji);
    }
    for t in TECHNIQUE_DEFS {
        push(t.id, t.label, t.group, t.emoji);
    }
    for t in TIME_DEFS {
        push(t.id, t.label, t.group, t.emoji);
    }
    for t in MOOD_DEFS {
        push(t.id, t.label, t.group, t.emoji);
    }
    out
}

fn option(id: &str, label: &str, emoji: &str) -> FilterOption {
    FilterOption {
        id: id.to_string(),
        label: label.to_string(),
        emoji: emoji.to_string(),
    }
}

/// Metadata that drives the UI filter panel: the allowed diet/dish/technique
/// values plus sensible slider bounds.
pub fn filter_meta() -> FilterMeta {
    FilterMeta {
        diets: vec![
            option("any", "Any", "🍽️"),
            option("vegan", "Vegan", "🌱"),
            option("vegetarian", "Vegetarian", "🥕"),
            option("pescatarian", "Pescatarian", "🐟"),
            option("non-veg", "Non-veg", "🍗"),
        ],
        dishes: DISH_DEFS
            .iter()
            .filter(|t| t.id != "other")
            .map(|t| option(t.id, t.label, t.emoji))
            .collect(),
        techniques: TECHNIQUE_DEFS
            .iter()
            .map(|t| option(t.id, t.label, t.emoji))
            .collect(),
        bounds: MacroBounds {
            kcal: 1200,
            protein: 60,
            carbs: 120,
            fat: 80,
            time: 90,
        },
    }
}
