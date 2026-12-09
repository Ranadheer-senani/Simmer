use serde::{Deserialize, Serialize};

use crate::analysis::Analysis;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Seed,
    Generated,
    Uploaded,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Cover {
    pub hue_a: u16,
    pub hue_b: u16,
    pub pattern: u8,
    pub glyph: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub id: String,
    pub title: String,
    pub blurb: String,
    pub archetype: String,
    pub cuisine: String,
    pub diet: Vec<String>,
    pub time_min: u32,
    pub servings: u32,
    pub ingredients: Vec<String>,
    pub steps: Vec<String>,
    pub tags: Vec<String>,
    pub origin: Origin,
    pub author: String,
    pub based_on: Vec<String>,
    pub seed: u64,
    pub cover: Cover,
    /// Human-readable provenance for grounded recipes (empty for generated
    /// cards). Older snapshots omit these fields.
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub source_url: String,
    /// Derived dish type, technique, diet class and per-serving nutrition.
    /// Older snapshots omit this and are re-analysed on load.
    #[serde(default)]
    pub analysis: Analysis,
}

impl Recipe {
    pub fn signature(&self) -> String {
        let mut tags = self.tags.clone();
        tags.sort();
        tags.dedup();
        format!("{}|{}", self.title.to_lowercase(), tags.join(","))
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Interest {
    pub tag: String,
    pub weight: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub name: String,
    pub bio: String,
    pub interests: Vec<Interest>,
    pub liked: Vec<String>,
    pub preset: bool,
}

impl User {
    pub fn weight(&self, tag: &str) -> f32 {
        self.interests
            .iter()
            .find(|i| i.tag == tag)
            .map(|i| i.weight)
            .unwrap_or(0.0)
    }

    pub fn has_interest(&self, tag: &str) -> bool {
        self.interests.iter().any(|i| i.tag == tag)
    }
}
