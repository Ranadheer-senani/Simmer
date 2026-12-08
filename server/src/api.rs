use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use axum::{
    extract::{Path, Query, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use simmer_engine::{
    analysis, eval, recommend, BootstrapResponse, Defaults, EvalReport, FeedMode, FeedOptions,
    FeedResponse, Filters, Interest, Metrics, NeighborsResponse, SavedResponse, SessionResponse,
    Store, UploadDraft, UploadResponse, UserSummary,
};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

use crate::persist;

pub struct AppState {
    pub store: RwLock<Store>,
    pub dirty: AtomicBool,
}

impl AppState {
    pub fn mark_dirty(&self) {
        self.dirty.store(true, Ordering::SeqCst);
    }
}

pub type Shared = Arc<AppState>;

fn default_threshold() -> f32 {
    0.45
}
fn default_mode() -> String {
    "hybrid".to_string()
}
fn default_seed() -> u64 {
    7
}
fn default_page() -> usize {
    12
}
fn default_true() -> bool {
    true
}

fn bootstrap_payload(store: &Store) -> BootstrapResponse {
    BootstrapResponse {
        users: store.summaries(),
        tags: store.tags.clone(),
        presets: store
            .users
            .iter()
            .filter(|u| u.preset)
            .map(|u| u.id.clone())
            .collect(),
        defaults: Defaults {
            threshold: default_threshold(),
            mode: default_mode(),
            page_size: default_page(),
            synthesis: true,
        },
        stats: store.stats(),
        filters: simmer_engine::taxonomy::filter_meta(),
    }
}

struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn not_found(message: &str) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.to_string(),
        }
    }
    fn bad_request(message: &str) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.to_string(),
        }
    }
    fn unauthorized(message: &str) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            message: message.to_string(),
        }
    }
    fn forbidden(message: &str) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            message: message.to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FeedQuery {
    #[serde(default = "default_threshold")]
    threshold: f32,
    #[serde(default = "default_mode")]
    mode: String,
    #[serde(default = "default_seed")]
    seed: u64,
    #[serde(default = "default_page")]
    page: usize,
    #[serde(default = "default_true")]
    synthesis: bool,
    #[serde(default)]
    diet: String,
    #[serde(default)]
    gluten_free: bool,
    #[serde(default)]
    dairy_free: bool,
    #[serde(default)]
    low_carb: bool,
    #[serde(default)]
    high_protein: bool,
    #[serde(default)]
    max_time: u32,
    #[serde(default)]
    max_kcal: u32,
    #[serde(default)]
    min_protein: u32,
    #[serde(default)]
    max_carbs: u32,
    #[serde(default)]
    max_fat: u32,
    #[serde(default)]
    dish: String,
    #[serde(default)]
    technique: String,
}

impl FeedQuery {
    fn filters(&self) -> Filters {
        Filters {
            diet: self.diet.clone(),
            gluten_free: self.gluten_free,
            dairy_free: self.dairy_free,
            low_carb: self.low_carb,
            high_protein: self.high_protein,
            max_time: self.max_time,
            max_kcal: self.max_kcal,
            min_protein: self.min_protein,
            max_carbs: self.max_carbs,
            max_fat: self.max_fat,
            dish: self.dish.clone(),
            technique: self.technique.clone(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommunityQuery {
    #[serde(default)]
    diet: String,
    #[serde(default)]
    gluten_free: bool,
    #[serde(default)]
    dairy_free: bool,
    #[serde(default)]
    low_carb: bool,
    #[serde(default)]
    high_protein: bool,
    #[serde(default)]
    max_time: u32,
    #[serde(default)]
    max_kcal: u32,
    #[serde(default)]
    min_protein: u32,
    #[serde(default)]
    max_carbs: u32,
    #[serde(default)]
    max_fat: u32,
    #[serde(default)]
    dish: String,
    #[serde(default)]
    technique: String,
    #[serde(default = "default_page")]
    limit: usize,
}

impl CommunityQuery {
    fn filters(&self) -> Filters {
        Filters {
            diet: self.diet.clone(),
            gluten_free: self.gluten_free,
            dairy_free: self.dairy_free,
            low_carb: self.low_carb,
            high_protein: self.high_protein,
            max_time: self.max_time,
            max_kcal: self.max_kcal,
            min_protein: self.min_protein,
            max_carbs: self.max_carbs,
            max_fat: self.max_fat,
            dish: self.dish.clone(),
            technique: self.technique.clone(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginBody {
    identifier: String,
    #[serde(default)]
    interests: Vec<Interest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TokenBody {
    token: String,
}

fn token_from(headers: &HeaderMap) -> Option<String> {
    if let Some(value) = headers.get("x-simmer-token") {
        if let Ok(text) = value.to_str() {
            if !text.trim().is_empty() {
                return Some(text.trim().to_string());
            }
        }
    }
    let value = headers.get("authorization")?.to_str().ok()?;
    value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

fn entropy() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED)
}

fn require_user(store: &Store, headers: &HeaderMap, id: &str) -> Result<usize, ApiError> {
    let token =
        token_from(headers).ok_or_else(|| ApiError::unauthorized("Sign in to do that."))?;
    let idx = store
        .user_for_token(&token)
        .ok_or_else(|| ApiError::unauthorized("Your session expired. Sign in again."))?;
    if store.users[idx].id != id {
        return Err(ApiError::forbidden(
            "You can only change your own profile.",
        ));
    }
    Ok(idx)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThresholdQuery {
    #[serde(default = "default_threshold")]
    threshold: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MetricsQuery {
    #[serde(default)]
    user_id: Option<String>,
    #[serde(default = "default_threshold")]
    threshold: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EvalQuery {
    #[serde(default = "default_threshold")]
    threshold: f32,
    #[serde(default = "default_page")]
    page: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LikeBody {
    item_id: String,
    liked: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileBody {
    interests: Vec<Interest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateUserBody {
    name: String,
    interests: Vec<Interest>,
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "ok": true, "service": "simmer-engine" }))
}

async fn log_http(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let query = request
        .uri()
        .query()
        .map(|q| format!("?{q}"))
        .unwrap_or_default();
    let started = std::time::Instant::now();
    let response = next.run(request).await;
    if path.starts_with("/api") {
        eprintln!(
            "[http] {} {}{} -> {} in {:.2} ms",
            method,
            path,
            query,
            response.status().as_u16(),
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    response
}

async fn bootstrap(State(state): State<Shared>) -> Json<BootstrapResponse> {
    let store = state.store.read().await;
    Json(bootstrap_payload(&store))
}

async fn reset(State(state): State<Shared>) -> Json<BootstrapResponse> {
    let mut store = state.store.write().await;
    *store = Store::seed();
    state.dirty.store(false, Ordering::SeqCst);
    persist::clear();
    Json(bootstrap_payload(&store))
}

async fn feed(
    State(state): State<Shared>,
    Path(id): Path<String>,
    Query(query): Query<FeedQuery>,
) -> Result<Json<FeedResponse>, ApiError> {
    let mut store = state.store.write().await;
    let idx = store
        .user_index(&id)
        .ok_or_else(|| ApiError::not_found("user not found"))?;
    let filters = query.filters();
    let options = FeedOptions {
        threshold: query.threshold.clamp(0.0, 1.0),
        mode: FeedMode::parse(&query.mode),
        seed: query.seed,
        page_size: query.page.clamp(4, 40),
        synthesis: query.synthesis,
        filters: filters.clone(),
    };
    let response = recommend::feed(&mut store, idx, &options);
    let debug = &response.debug;
    eprintln!(
        "[route] user={} mode={} x={:.2} seed={} page={} filters={} -> branch={} qualified={} cards={} generated={} gen_ms={:.2} total_ms={:.2}",
        id,
        options.mode.as_str(),
        options.threshold,
        options.seed,
        options.page_size,
        filters.active_count(),
        debug.branch,
        debug.qualified_count,
        response.cards.len(),
        debug.generated_count,
        debug.gen_ms,
        debug.total_ms
    );
    if debug.generated_count > 0 {
        state.mark_dirty();
    }
    Ok(Json(response))
}

async fn saved(
    State(state): State<Shared>,
    Path(id): Path<String>,
) -> Result<Json<SavedResponse>, ApiError> {
    let store = state.store.read().await;
    let idx = store
        .user_index(&id)
        .ok_or_else(|| ApiError::not_found("user not found"))?;
    Ok(Json(recommend::saved(&store, idx)))
}

async fn neighbors(
    State(state): State<Shared>,
    Path(id): Path<String>,
    Query(query): Query<ThresholdQuery>,
) -> Result<Json<NeighborsResponse>, ApiError> {
    let store = state.store.read().await;
    let idx = store
        .user_index(&id)
        .ok_or_else(|| ApiError::not_found("user not found"))?;
    Ok(Json(recommend::neighbors(
        &store,
        idx,
        query.threshold.clamp(0.0, 1.0),
    )))
}

async fn metrics(
    State(state): State<Shared>,
    Query(query): Query<MetricsQuery>,
) -> Json<Metrics> {
    let store = state.store.read().await;
    let idx = query
        .user_id
        .as_ref()
        .and_then(|id| store.user_index(id));
    Json(recommend::metrics(
        &store,
        idx,
        query.threshold.clamp(0.0, 1.0),
    ))
}

async fn run_eval(
    State(state): State<Shared>,
    Query(query): Query<EvalQuery>,
) -> Json<EvalReport> {
    let store = state.store.read().await;
    Json(eval::run(
        &store,
        query.threshold.clamp(0.0, 1.0),
        query.page.clamp(4, 20),
    ))
}

async fn like(
    State(state): State<Shared>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<LikeBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut store = state.store.write().await;
    let idx = require_user(&store, &headers, &id)?;
    let changed = store.toggle_like(idx, &body.item_id, body.liked);
    if !changed {
        return Err(ApiError::bad_request("unknown recipe"));
    }
    state.mark_dirty();
    Ok(Json(json!({
        "ok": true,
        "likeCount": store.users[idx].liked.len()
    })))
}

async fn update_profile(
    State(state): State<Shared>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<ProfileBody>,
) -> Result<Json<UserSummary>, ApiError> {
    let mut store = state.store.write().await;
    let idx = require_user(&store, &headers, &id)?;
    if body.interests.len() > 60 {
        return Err(ApiError::bad_request("too many interests"));
    }
    store.update_interests(idx, body.interests);
    state.mark_dirty();
    Ok(Json(store.summary(idx)))
}

async fn create_user(
    State(state): State<Shared>,
    Json(body): Json<CreateUserBody>,
) -> Result<Json<UserSummary>, ApiError> {
    if body.interests.is_empty() {
        return Err(ApiError::bad_request("pick at least one interest"));
    }
    if body.interests.len() > 60 {
        return Err(ApiError::bad_request("too many interests"));
    }
    let mut store = state.store.write().await;
    let user = store.add_user(&body.name, body.interests);
    let idx = store.user_index(&user.id).unwrap_or(0);
    state.mark_dirty();
    Ok(Json(store.summary(idx)))
}

async fn login(
    State(state): State<Shared>,
    Json(body): Json<LoginBody>,
) -> Result<Json<SessionResponse>, ApiError> {
    let identifier = body.identifier.trim();
    if identifier.is_empty() {
        return Err(ApiError::bad_request("Enter a name or handle."));
    }
    let mut store = state.store.write().await;
    let idx = match store.find_user(identifier) {
        Some(idx) => idx,
        None => {
            if body.interests.is_empty() {
                return Err(ApiError::not_found(
                    "No profile matches that name. Pick an existing cook or create a profile.",
                ));
            }
            if body.interests.len() > 60 {
                return Err(ApiError::bad_request("too many interests"));
            }
            let user = store.add_user(identifier, body.interests);
            store.user_index(&user.id).unwrap_or(0)
        }
    };
    let token = store.issue_session(idx, entropy());
    state.mark_dirty();
    Ok(Json(SessionResponse {
        token,
        user: store.summary(idx),
    }))
}

async fn session_me(
    State(state): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<SessionResponse>, ApiError> {
    let store = state.store.read().await;
    let token =
        token_from(&headers).ok_or_else(|| ApiError::unauthorized("Not signed in."))?;
    let idx = store
        .user_for_token(&token)
        .ok_or_else(|| ApiError::unauthorized("Your session expired. Sign in again."))?;
    Ok(Json(SessionResponse {
        token,
        user: store.summary(idx),
    }))
}

async fn logout(
    State(state): State<Shared>,
    Json(body): Json<TokenBody>,
) -> Json<serde_json::Value> {
    let mut store = state.store.write().await;
    store.logout(&body.token);
    state.mark_dirty();
    Json(json!({ "ok": true }))
}

async fn community(
    State(state): State<Shared>,
    Query(query): Query<CommunityQuery>,
) -> Json<Vec<simmer_engine::Recipe>> {
    let store = state.store.read().await;
    Json(store.community(&query.filters(), query.limit.clamp(1, 80)))
}

async fn analyze_recipe(Json(draft): Json<UploadDraft>) -> Json<simmer_engine::Analysis> {
    Json(analysis::analyze_draft(&draft))
}

async fn upload_recipe(
    State(state): State<Shared>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(draft): Json<UploadDraft>,
) -> Result<Json<UploadResponse>, ApiError> {
    let mut store = state.store.write().await;
    let idx = require_user(&store, &headers, &id)?;
    let author = store.users[idx].id.clone();
    let recipe_id = store.next_upload_id(&author);
    let seed = entropy() ^ (recipe_id.len() as u64) << 16;
    let recipe = analysis::build_upload(&draft, &author, &recipe_id, seed)
        .map_err(|message| ApiError::bad_request(&message))?;
    let analysis = recipe.analysis.clone();
    store.add_upload(recipe.clone());
    state.mark_dirty();
    eprintln!(
        "[upload] user={} id={} \"{}\" dish={} diet={} kcal={}",
        author, recipe_id, recipe.title, analysis.dish_type, analysis.diet_kind, analysis.macros.kcal
    );
    Ok(Json(UploadResponse {
        recipe,
        analysis,
        user: store.summary(idx),
    }))
}

pub fn router(state: Shared) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/bootstrap", get(bootstrap))
        .route("/reset", post(reset))
        .route("/eval", post(run_eval))
        .route("/metrics", get(metrics))
        .route("/community", get(community))
        .route("/recipes/analyze", post(analyze_recipe))
        .route("/auth/login", post(login))
        .route("/auth/me", get(session_me))
        .route("/auth/logout", post(logout))
        .route("/users", post(create_user))
        .route("/users/{id}/feed", get(feed))
        .route("/users/{id}/saved", get(saved))
        .route("/users/{id}/neighbors", get(neighbors))
        .route("/users/{id}/likes", post(like))
        .route("/users/{id}/recipes", post(upload_recipe))
        .route("/users/{id}/profile", put(update_profile))
        .with_state(state);

    let dist = std::env::var("SIMMER_UI")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/dist"));
    let index = dist.join("index.html");
    let app = Router::new()
        .nest("/api", api)
        .layer(middleware::from_fn(log_http))
        .layer(CorsLayer::permissive());

    if index.exists() {
        app.fallback_service(ServeDir::new(dist).fallback(ServeFile::new(index)))
    } else {
        app.route(
            "/",
            get(|| async {
                "Simmer API is running. The UI bundle is missing: run `npm --prefix ui install && npm --prefix ui run build`, or use `npm --prefix ui run dev` and open http://localhost:5173."
            }),
        )
    }
}
