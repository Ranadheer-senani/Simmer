use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use axum::{
    extract::{Path, Query, Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use simmer_engine::{
    eval, recommend, BootstrapResponse, Defaults, EvalReport, FeedMode, FeedOptions, FeedResponse,
    Interest, Metrics, NeighborsResponse, SavedResponse, Store, UserSummary,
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
    let options = FeedOptions {
        threshold: query.threshold.clamp(0.0, 1.0),
        mode: FeedMode::parse(&query.mode),
        seed: query.seed,
        page_size: query.page.clamp(4, 40),
        synthesis: query.synthesis,
    };
    let response = recommend::feed(&mut store, idx, &options);
    let debug = &response.debug;
    eprintln!(
        "[route] user={} mode={} x={:.2} seed={} page={} -> branch={} qualified={} cards={} generated={} gen_ms={:.2} total_ms={:.2}",
        id,
        options.mode.as_str(),
        options.threshold,
        options.seed,
        options.page_size,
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
    Json(body): Json<LikeBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut store = state.store.write().await;
    let idx = store
        .user_index(&id)
        .ok_or_else(|| ApiError::not_found("user not found"))?;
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
    Json(body): Json<ProfileBody>,
) -> Result<Json<UserSummary>, ApiError> {
    let mut store = state.store.write().await;
    let idx = store
        .user_index(&id)
        .ok_or_else(|| ApiError::not_found("user not found"))?;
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

pub fn router(state: Shared) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/bootstrap", get(bootstrap))
        .route("/reset", post(reset))
        .route("/eval", post(run_eval))
        .route("/metrics", get(metrics))
        .route("/users", post(create_user))
        .route("/users/{id}/feed", get(feed))
        .route("/users/{id}/saved", get(saved))
        .route("/users/{id}/neighbors", get(neighbors))
        .route("/users/{id}/likes", post(like))
        .route("/users/{id}/profile", put(update_profile))
        .with_state(state);

    let dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/dist");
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
