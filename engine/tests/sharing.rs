use simmer_engine::{recommend, FeedMode, FeedOptions, Store};

fn options(seed: u64, page_size: usize, mode: FeedMode) -> FeedOptions {
    FeedOptions {
        threshold: 0.45,
        mode,
        seed,
        page_size,
        synthesis: true,
        filters: Default::default(),
    }
}

#[test]
fn saved_generated_recipe_is_served_to_a_neighbor() {
    let mut store = Store::seed();
    let nia = store.user_index("u-nia").expect("preset exists");

    let feed = recommend::feed(&mut store, nia, &options(42, 12, FeedMode::Hybrid));
    assert_eq!(feed.debug.branch, "generative");
    let generated: Vec<String> = feed
        .cards
        .iter()
        .filter(|card| card.recipe.origin == simmer_engine::Origin::Generated)
        .map(|card| card.recipe.id.clone())
        .collect();
    assert_eq!(generated.len(), 12);

    // Saving one card publishes it; the other eleven stay private.
    assert!(store.toggle_like(nia, &generated[0], true));
    let saved_id = generated[0].clone();
    let private: Vec<String> = generated[1..].to_vec();

    // A new profile with Nia's exact interests is a perfect neighbor.
    let interests = store.users[nia].interests.clone();
    let twin = store.add_user("Nia Twin", interests);
    let twin_idx = store.user_index(&twin.id).expect("twin exists");

    let twin_feed = recommend::feed(
        &mut store,
        twin_idx,
        &options(1, 40, FeedMode::Collaborative),
    );
    let ids: Vec<&str> = twin_feed
        .cards
        .iter()
        .map(|card| card.recipe.id.as_str())
        .collect();

    assert!(
        ids.contains(&saved_id.as_str()),
        "saved generated card should reach a qualified neighbor"
    );
    let served = twin_feed
        .cards
        .iter()
        .find(|card| card.recipe.id == saved_id)
        .expect("card present");
    assert_eq!(served.recipe.author, "u-nia");
    assert!(served.reason.text.starts_with("Liked by Nia Osei"));

    for id in &private {
        assert!(
            !ids.contains(&id.as_str()),
            "unsaved generated card {id} must stay private"
        );
    }
}

#[test]
fn snapshot_round_trip_keeps_saves_and_generated_recipes() {
    let mut store = Store::seed();
    let nia = store.user_index("u-nia").expect("preset exists");
    let feed = recommend::feed(&mut store, nia, &options(9, 6, FeedMode::Generative));
    let saved_id = feed.cards[0].recipe.id.clone();
    assert!(store.toggle_like(nia, &saved_id, true));

    let restored = Store::from_snapshot(store.snapshot());
    let nia = restored.user_index("u-nia").expect("preset survives");
    let shelf = recommend::saved(&restored, nia);

    assert_eq!(shelf.cards.len(), 1);
    assert_eq!(shelf.cards[0].recipe.id, saved_id);
    assert_eq!(shelf.cards[0].recipe.author, "u-nia");
    assert_eq!(shelf.cards[0].reason.text, "Composed for you");
}
