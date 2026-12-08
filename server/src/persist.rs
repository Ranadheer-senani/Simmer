use std::fs;
use std::io;
use std::path::PathBuf;

use simmer_engine::{Snapshot, Store};

/// Where the demo remembers its generated recipes, saves and custom users.
/// Override with `SIMMER_DATA=/path/to/state.json`.
pub fn path() -> PathBuf {
    if let Ok(path) = std::env::var("SIMMER_DATA") {
        return PathBuf::from(path);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/state.json")
}

pub fn load() -> Option<Store> {
    let path = path();
    let bytes = fs::read(&path).ok()?;
    match serde_json::from_slice::<Snapshot>(&bytes) {
        Ok(snapshot) if snapshot.version >= 1 => {
            eprintln!(
                "[persist] restored {} users / {} recipes from {} (snapshot v{})",
                snapshot.users.len(),
                snapshot.recipes.len(),
                path.display(),
                snapshot.version
            );
            Some(Store::from_snapshot(snapshot))
        }
        Ok(snapshot) => {
            eprintln!(
                "[persist] ignoring {}: unsupported snapshot version {}",
                path.display(),
                snapshot.version
            );
            None
        }
        Err(err) => {
            eprintln!(
                "[persist] could not parse {}: {err}; starting from seed",
                path.display()
            );
            None
        }
    }
}

pub fn write(snapshot: &Snapshot) -> io::Result<()> {
    let path = path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec(snapshot)
        .map_err(|err| io::Error::new(io::ErrorKind::Other, err))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn save(store: &Store) -> io::Result<()> {
    let started = std::time::Instant::now();
    let snapshot = store.snapshot();
    write(&snapshot)?;
    eprintln!(
        "[persist] saved {} users / {} recipes in {:.1} ms -> {}",
        snapshot.users.len(),
        snapshot.recipes.len(),
        started.elapsed().as_secs_f64() * 1000.0,
        path().display()
    );
    Ok(())
}

/// Reset means "forget runtime state and start from the deterministic seed".
pub fn clear() {
    let path = path();
    match fs::remove_file(&path) {
        Ok(()) => eprintln!("[persist] removed {}", path.display()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => eprintln!("[persist] could not remove {}: {err}", path.display()),
    }
}
