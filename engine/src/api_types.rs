use serde::Serialize;

use crate::domain::Interest;
use crate::taxonomy::TagInfo;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSummary {
    pub id: String,
    pub name: String,
    pub bio: String,
    pub interest_count: usize,
    pub like_count: usize,
    pub preset: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub users: usize,
    pub recipes: usize,
    pub generated: usize,
    pub uploaded: usize,
    pub likes: usize,
    pub tags: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Defaults {
    pub threshold: f32,
    pub mode: String,
    pub page_size: usize,
    pub synthesis: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterOption {
    pub id: String,
    pub label: String,
    /// Optional emoji / glyph for chips.
    pub emoji: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroBounds {
    pub kcal: u32,
    pub protein: u32,
    pub carbs: u32,
    pub fat: u32,
    pub time: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterMeta {
    pub diets: Vec<FilterOption>,
    pub dishes: Vec<FilterOption>,
    pub techniques: Vec<FilterOption>,
    pub bounds: MacroBounds,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapResponse {
    pub users: Vec<UserSummary>,
    pub tags: Vec<TagInfo>,
    pub presets: Vec<String>,
    pub defaults: Defaults,
    pub stats: Stats,
    pub filters: FilterMeta,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    pub token: String,
    pub user: UserSummary,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    pub recipe: crate::domain::Recipe,
    pub analysis: crate::analysis::Analysis,
    pub user: UserSummary,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceUser {
    pub id: String,
    pub name: String,
    pub sim: f32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardReason {
    pub kind: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedCard {
    pub recipe: crate::domain::Recipe,
    pub reason: CardReason,
    pub score: f32,
    pub sources: Vec<SourceUser>,
    pub liked: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeighborInfo {
    pub id: String,
    pub name: String,
    pub sim: f32,
    pub shared: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistBucket {
    pub label: String,
    pub count: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedDebug {
    pub best_sim: f32,
    pub threshold: f32,
    pub branch: String,
    pub qualified_count: usize,
    pub qualified: Vec<NeighborInfo>,
    pub top: Vec<NeighborInfo>,
    pub histogram: Vec<HistBucket>,
    pub generated_count: usize,
    /// Cards that satisfy every active filter.
    pub exact_count: usize,
    /// Cards added by the minimum-results safety net, labelled as near matches.
    pub relaxed_count: usize,
    pub total_users: usize,
    pub gen_ms: f64,
    pub total_ms: f64,
    pub note: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub fallback_rate: f32,
    pub avg_best_sim: f32,
    pub best_sim: f32,
    pub qualified_neighbors: usize,
    pub corpus_size: usize,
    pub generated_count: usize,
    pub seed_count: usize,
    pub coverage: f32,
    pub tag_count: usize,
    pub user_count: usize,
    pub like_count: usize,
    pub avg_likes: f32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedResponse {
    pub user: UserSummary,
    pub interests: Vec<Interest>,
    pub cards: Vec<FeedCard>,
    pub debug: FeedDebug,
    pub metrics: Metrics,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedResponse {
    pub user: UserSummary,
    pub cards: Vec<FeedCard>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeighborsResponse {
    pub best_sim: f32,
    pub threshold: f32,
    pub qualified: Vec<NeighborInfo>,
    pub top: Vec<NeighborInfo>,
    pub histogram: Vec<HistBucket>,
    pub total_users: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetrievalMetrics {
    pub mode: String,
    pub precision: f32,
    pub recall: f32,
    pub ndcg: f32,
    pub hit_rate: f32,
    pub coverage: f32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenQuality {
    pub mode: String,
    pub validity: f32,
    pub relevance: f32,
    pub diversity: f32,
    pub duplicates: f32,
    pub avg_tags: f32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SweepPoint {
    pub threshold: f32,
    pub fallback_rate: f32,
    pub ndcg: f32,
    pub coverage: f32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvalReport {
    pub users: usize,
    pub holdout_likes: usize,
    pub page_size: usize,
    pub threshold: f32,
    pub retrieval: Vec<RetrievalMetrics>,
    pub generation: Vec<GenQuality>,
    pub sweep: Vec<SweepPoint>,
    pub notes: Vec<String>,
    pub elapsed_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedMode {
    Collaborative,
    Hybrid,
    Generative,
}

impl FeedMode {
    pub fn parse(raw: &str) -> Self {
        match raw {
            "cf" | "collaborative" => FeedMode::Collaborative,
            "gen" | "generative" => FeedMode::Generative,
            _ => FeedMode::Hybrid,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            FeedMode::Collaborative => "cf",
            FeedMode::Hybrid => "hybrid",
            FeedMode::Generative => "gen",
        }
    }
}

#[derive(Clone, Debug)]
pub struct FeedOptions {
    pub threshold: f32,
    pub mode: FeedMode,
    pub seed: u64,
    pub page_size: usize,
    pub synthesis: bool,
    pub filters: crate::filters::Filters,
}
