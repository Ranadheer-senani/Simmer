mod api;
mod persist;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use simmer_engine::Store;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    let store = match persist::load() {
        Some(store) => store,
        None => {
            let seeded = Store::seed();
            eprintln!(
                "[persist] starting from deterministic seed ({} recipes); state file: {}",
                seeded.recipes.len(),
                persist::path().display()
            );
            seeded
        }
    };

    let state = Arc::new(api::AppState {
        store: RwLock::new(store),
        dirty: AtomicBool::new(false),
    });

    // Coalesce writes: generation and likes mark the store dirty, and the
    // snapshot is flushed at most once per second.
    let saver = state.clone();
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            if saver.dirty.swap(false, Ordering::SeqCst) {
                let store = saver.store.read().await;
                if let Err(err) = persist::save(&store) {
                    eprintln!("[persist] autosave failed: {err}");
                    saver.dirty.store(true, Ordering::SeqCst);
                }
            }
        }
    });

    let shutdown = state.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let store = shutdown.store.read().await;
            if shutdown.dirty.swap(false, Ordering::SeqCst) {
                if let Err(err) = persist::save(&store) {
                    eprintln!("[persist] shutdown save failed: {err}");
                }
            }
            std::process::exit(0);
        }
    });

    let app = api::router(state);
    let host = std::env::var("HOST")
        .or_else(|_| std::env::var("SIMMER_HOST"))
        .unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = std::env::var("PORT")
        .or_else(|_| std::env::var("SIMMER_PORT"))
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|err| panic!("failed to bind {addr}: {err}"));

    println!("Simmer engine listening on http://{addr}");
    println!("API health: http://{addr}/api/health");

    axum::serve(listener, app)
        .await
        .unwrap_or_else(|err| panic!("server error: {err}"));
}
