use simmer_engine::{recommend, Store};

#[test]
fn presets_route_as_expected() {
    let store = Store::seed();
    let vectors = recommend::all_vectors(&store);
    let mut results = Vec::new();
    for id in ["u-maya", "u-diego", "u-amina", "u-nia", "u-elena"] {
        let idx = store.user_index(id).expect("preset exists");
        let mut sims = recommend::sims_from(&vectors, idx);
        sims.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let best = sims[0].1;
        let second = sims.get(1).map(|x| x.1).unwrap_or(0.0);
        println!(
            "{} best={:.3} second={:.3} top={}",
            id, best, second, store.users[sims[0].0].name
        );
        results.push((id, best));
    }
    let maya = results.iter().find(|(id, _)| *id == "u-maya").unwrap().1;
    let nia = results.iter().find(|(id, _)| *id == "u-nia").unwrap().1;
    assert!(maya > 0.45, "broad preset should clear the demo threshold, got {maya}");
    assert!(nia < 0.45, "niche preset should fall back to generation, got {nia}");
}
