use serde::{Deserialize, Serialize};

use crate::domain::Recipe;

/// User-facing feed filters. All ranges are per serving. Zero / empty means
/// "no constraint", so a default-constructed `Filters` matches everything.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Filters {
    /// "", "any", "vegan", "vegetarian", "pescatarian", "non-veg".
    #[serde(default)]
    pub diet: String,
    #[serde(default)]
    pub gluten_free: bool,
    #[serde(default)]
    pub dairy_free: bool,
    #[serde(default)]
    pub low_carb: bool,
    #[serde(default)]
    pub high_protein: bool,
    #[serde(default)]
    pub max_time: u32,
    #[serde(default)]
    pub max_kcal: u32,
    #[serde(default)]
    pub min_protein: u32,
    #[serde(default)]
    pub max_carbs: u32,
    #[serde(default)]
    pub max_fat: u32,
    #[serde(default)]
    pub dish: String,
    #[serde(default)]
    pub technique: String,
}

#[derive(Clone, Debug)]
pub struct Relaxation {
    pub filters: Filters,
    /// Human labels for the constraints this stage gives up, e.g.
    /// `["≤ 600 kcal", "≤ 20 min"]`.
    pub dropped: Vec<String>,
}

fn add_relaxation(original: &Filters, next: &Filters, out: &mut Vec<Relaxation>) {
    if next == original {
        return;
    }
    let labels = next.describe();
    let dropped: Vec<String> = original
        .describe()
        .into_iter()
        .filter(|label| !labels.contains(label))
        .collect();
    if dropped.is_empty() {
        return;
    }
    if out
        .last()
        .map(|previous| previous.filters == *next)
        .unwrap_or(false)
    {
        return;
    }
    out.push(Relaxation {
        filters: next.clone(),
        dropped,
    });
}

impl Filters {
    pub fn is_empty(&self) -> bool {
        self.active_count() == 0
    }

    /// Progressively looser filter sets, from "drop the macro sliders first" to
    /// "drop the dietary constraint last". Used only when the exact feed would
    /// otherwise fall below the guaranteed minimum result count; every card
    /// built from these is labelled as a near match.
    pub fn relaxations(&self) -> Vec<Relaxation> {
        let mut out: Vec<Relaxation> = Vec::new();
        let mut next = self.clone();

        next.max_kcal = 0;
        next.min_protein = 0;
        next.max_carbs = 0;
        next.max_fat = 0;
        add_relaxation(self, &next, &mut out);

        next.low_carb = false;
        next.high_protein = false;
        add_relaxation(self, &next, &mut out);

        next.max_time = 0;
        add_relaxation(self, &next, &mut out);

        next.technique.clear();
        add_relaxation(self, &next, &mut out);

        next.dish.clear();
        add_relaxation(self, &next, &mut out);

        next.gluten_free = false;
        next.dairy_free = false;
        add_relaxation(self, &next, &mut out);

        next.diet.clear();
        add_relaxation(self, &next, &mut out);

        out
    }

    pub fn active_count(&self) -> usize {
        let mut n = 0;
        if !self.diet.is_empty() && self.diet != "any" {
            n += 1;
        }
        n + [
            self.gluten_free,
            self.dairy_free,
            self.low_carb,
            self.high_protein,
            self.max_time > 0,
            self.max_kcal > 0,
            self.min_protein > 0,
            self.max_carbs > 0,
            self.max_fat > 0,
            !self.dish.is_empty(),
            !self.technique.is_empty(),
        ]
        .iter()
        .filter(|v| **v)
        .count()
    }

    pub fn matches(&self, recipe: &Recipe) -> bool {
        let a = &recipe.analysis;
        match self.diet.as_str() {
            "vegan" => {
                if !a.vegan {
                    return false;
                }
            }
            "vegetarian" => {
                if !a.vegetarian {
                    return false;
                }
            }
            "pescatarian" => {
                if !a.pescatarian {
                    return false;
                }
            }
            "non-veg" => {
                if !(a.diet_kind == "omnivore" || a.diet_kind == "pescatarian") {
                    return false;
                }
            }
            _ => {}
        }
        if self.gluten_free && !a.gluten_free {
            return false;
        }
        if self.dairy_free && !a.dairy_free {
            return false;
        }
        if self.low_carb && !(a.low_carb || a.macros.carbs <= 25) {
            return false;
        }
        if self.high_protein && !(a.high_protein || a.macros.protein >= 25) {
            return false;
        }
        if self.max_time > 0 && recipe.time_min > self.max_time {
            return false;
        }
        if self.max_kcal > 0 && a.macros.kcal > self.max_kcal {
            return false;
        }
        if self.min_protein > 0 && a.macros.protein < self.min_protein {
            return false;
        }
        if self.max_carbs > 0 && a.macros.carbs > self.max_carbs {
            return false;
        }
        if self.max_fat > 0 && a.macros.fat > self.max_fat {
            return false;
        }
        if !self.dish.is_empty() && a.dish_type != self.dish {
            return false;
        }
        if !self.technique.is_empty() && a.technique != self.technique {
            return false;
        }
        true
    }

    pub fn describe(&self) -> Vec<String> {
        let mut out = Vec::new();
        match self.diet.as_str() {
            "vegan" => out.push("Vegan".to_string()),
            "vegetarian" => out.push("Vegetarian".to_string()),
            "pescatarian" => out.push("Pescatarian".to_string()),
            "non-veg" => out.push("Non-veg".to_string()),
            _ => {}
        }
        if self.gluten_free {
            out.push("Gluten free".to_string());
        }
        if self.dairy_free {
            out.push("Dairy free".to_string());
        }
        if self.low_carb {
            out.push("Low carb".to_string());
        }
        if self.high_protein {
            out.push("High protein".to_string());
        }
        if self.max_time > 0 {
            out.push(format!("≤ {} min", self.max_time));
        }
        if self.max_kcal > 0 {
            out.push(format!("≤ {} kcal", self.max_kcal));
        }
        if self.min_protein > 0 {
            out.push(format!("≥ {} g protein", self.min_protein));
        }
        if self.max_carbs > 0 {
            out.push(format!("≤ {} g carbs", self.max_carbs));
        }
        if self.max_fat > 0 {
            out.push(format!("≤ {} g fat", self.max_fat));
        }
        if !self.dish.is_empty() {
            out.push(crate::taxonomy::dish_label(&self.dish).to_string());
        }
        if !self.technique.is_empty() {
            out.push(crate::taxonomy::technique_label(&self.technique).to_string());
        }
        out
    }

    /// The strongest plant-based constraint, for the grammar.
    pub fn diet_mode(&self) -> Option<&str> {
        match self.diet.as_str() {
            "vegan" => Some("vegan"),
            "vegetarian" => Some("vegetarian"),
            "pescatarian" => Some("pescatarian"),
            "non-veg" => Some("non-veg"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator;

    fn vegan_profile() -> std::collections::HashMap<String, f32> {
        [
            ("mediterranean", 0.9),
            ("vegan", 0.9),
            ("chickpeas", 0.8),
            ("quick", 0.8),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), *v))
        .collect()
    }

    #[test]
    fn default_filters_match_everything() {
        let recipe = generator::generate(&vegan_profile(), "u", "g1", 3, crate::Origin::Generated);
        assert!(Filters::default().matches(&recipe));
    }

    #[test]
    fn diet_filter_is_strict() {
        let filters = Filters {
            diet: "non-veg".to_string(),
            ..Default::default()
        };
        for seed in 0..40 {
            let mut profile = vegan_profile();
            profile.insert("chicken".to_string(), 0.9);
            let recipe = generator::generate(&profile, "u", "g2", seed, crate::Origin::Generated);
            // Non-veg is a filter, not a generator instruction, so only assert
            // that vegan recipes are excluded.
            if recipe.analysis.vegan {
                assert!(!filters.matches(&recipe));
            }
        }
    }
}
