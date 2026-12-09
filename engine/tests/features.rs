use std::collections::HashMap;

use simmer_engine::{
    analysis, recommend, FeedMode, FeedOptions, Filters, Origin, Store, UploadDraft,
};

fn options(filters: Filters, mode: FeedMode, seed: u64) -> FeedOptions {
    FeedOptions {
        threshold: 0.45,
        mode,
        seed,
        page_size: 12,
        synthesis: false,
        filters,
    }
}

#[test]
fn generated_feed_honours_diet_and_time_filters() {
    let mut store = Store::seed();
    let idx = store.user_index("u-maya").expect("preset");
    let filters = Filters {
        diet: "vegan".to_string(),
        max_time: 25,
        ..Default::default()
    };
    let feed = recommend::feed(&mut store, idx, &options(filters.clone(), FeedMode::Generative, 5));
    assert!(!feed.cards.is_empty());
    for card in &feed.cards {
        if card.reason.kind == "relaxed" {
            continue;
        }
        assert!(
            filters.matches(&card.recipe),
            "{} escaped filters (vegan={}, time={})",
            card.recipe.title,
            card.recipe.analysis.vegan,
            card.recipe.time_min
        );
        assert!(card.recipe.time_min <= 25);
    }
}

#[test]
fn high_protein_filter_keeps_only_protein_rich_cards() {
    let mut store = Store::seed();
    let idx = store.user_index("u-maya").expect("preset");
    let filters = Filters {
        high_protein: true,
        min_protein: 30,
        ..Default::default()
    };
    let feed = recommend::feed(&mut store, idx, &options(filters, FeedMode::Generative, 11));
    assert!(!feed.cards.is_empty());
    for card in &feed.cards {
        if card.reason.kind == "relaxed" {
            continue;
        }
        assert!(
            card.recipe.analysis.macros.protein >= 30,
            "{} has only {} g protein",
            card.recipe.title,
            card.recipe.analysis.macros.protein
        );
    }
}

#[test]
fn uploaded_recipe_is_public_and_reaches_community() {
    let mut store = Store::seed();
    let maya = store.user_index("u-maya").expect("preset");
    let author = store.users[maya].id.clone();
    let id = store.next_upload_id(&author);
    let draft = UploadDraft {
        title: "Smoky Tomato & White Bean Stew".to_string(),
        blurb: String::new(),
        cuisine: "mediterranean".to_string(),
        servings: 4,
        time_min: 35,
        ingredients: vec![
            "2 tins white beans".to_string(),
            "1 tin tomatoes".to_string(),
            "2 cloves garlic".to_string(),
            "2 tbsp olive oil".to_string(),
            "1 tsp smoked paprika".to_string(),
        ],
        steps: vec![
            "Soften the garlic in olive oil.".to_string(),
            "Add tomatoes and beans and simmer 20 minutes.".to_string(),
            "Finish with smoked paprika.".to_string(),
        ],
        diet: Vec::new(),
        tags: Vec::new(),
        hue: Some(12),
    };
    let recipe = analysis::build_upload(&draft, &author, &id, 7).expect("valid upload");
    assert_eq!(recipe.origin, Origin::Uploaded);
    assert_eq!(recipe.analysis.dish_type, "stew");
    assert!(recipe.analysis.vegan);
    store.add_upload(recipe.clone());

    let community = store.community(&Filters::default(), 5);
    assert_eq!(community[0].id, recipe.id);

    // Uploads are not private: a plain generative feed can include them, and
    // the global stats count them.
    assert_eq!(store.stats().uploaded, 1);

    // Community filtering by a contradictory diet excludes it.
    let meat_only = Filters {
        diet: "non-veg".to_string(),
        ..Default::default()
    };
    assert!(store.community(&meat_only, 5).iter().all(|r| r.id != recipe.id));
}

#[test]
fn sessions_and_uploads_survive_a_snapshot() {
    let mut store = Store::seed();
    let maya = store.user_index("u-maya").expect("preset");
    let token = store.issue_session(maya, 12345);
    assert_eq!(store.user_for_token(&token), Some(maya));

    let restored = Store::from_snapshot(store.snapshot());
    let restored_idx = restored.user_for_token(&token).expect("session survives");
    assert_eq!(restored.users[restored_idx].id, "u-maya");
}

#[test]
fn filter_profiles_can_be_serialised_for_the_ui() {
    let filters = Filters {
        diet: "vegetarian".to_string(),
        gluten_free: true,
        max_kcal: 600,
        dish: "bowl".to_string(),
        ..Default::default()
    };
    let json = serde_json::to_string(&filters).expect("filters serialize");
    assert!(json.contains("\"glutenFree\":true"));
    let restored: Filters = serde_json::from_str(&json).expect("filters deserialize");
    assert_eq!(restored, filters);
}

#[test]
fn profile_still_routes_under_default_filters() {
    // Guard against filters accidentally changing the cold-start behaviour.
    let mut store = Store::seed();
    let nia = store.user_index("u-nia").expect("preset");
    let feed = recommend::feed(&mut store, nia, &options(Filters::default(), FeedMode::Hybrid, 42));
    assert_eq!(feed.debug.branch, "generative");
    assert_eq!(feed.cards.len(), 12);
    let mut tags: HashMap<&str, usize> = HashMap::new();
    for card in &feed.cards {
        for tag in &card.recipe.tags {
            *tags.entry(tag.as_str()).or_default() += 1;
        }
    }
    assert!(!tags.is_empty());
}


#[test]
fn non_veg_filter_overrides_a_plant_forward_profile() {
    // Maya's interests lean vegetarian-ish; an explicit non-veg request must
    // still produce meat or fish, not cheese-and-egg cards.
    let mut store = Store::seed();
    let maya = store.user_index("u-maya").expect("preset");
    let filters = Filters {
        diet: "non-veg".to_string(),
        ..Default::default()
    };
    let feed = recommend::feed(&mut store, maya, &options(filters.clone(), FeedMode::Generative, 3));
    assert!(!feed.cards.is_empty());
    for card in &feed.cards {
        assert!(
            filters.matches(&card.recipe),
            "{} slipped through the non-veg filter ({:?})",
            card.recipe.title,
            card.recipe.diet
        );
        assert_ne!(card.recipe.analysis.diet_kind, "vegan");
        assert_ne!(card.recipe.analysis.diet_kind, "vegetarian");
    }
}

#[test]
fn the_same_seed_under_different_filters_does_not_reuse_cards() {
    // Generated IDs used to be keyed only by (user, seed, index), so a second
    // request with a new dish filter could receive the cached unfiltered card.
    let mut store = Store::seed();
    let maya = store.user_index("u-maya").expect("preset");
    let grill = Filters {
        dish: "grill".to_string(),
        ..Default::default()
    };
    let salad = Filters {
        dish: "salad".to_string(),
        ..Default::default()
    };
    let first = recommend::feed(&mut store, maya, &options(grill.clone(), FeedMode::Generative, 8));
    for card in &first.cards {
        if card.reason.kind == "relaxed" {
            continue;
        }
        assert_eq!(card.recipe.analysis.dish_type, "grill", "{}", card.recipe.title);
    }
    let second = recommend::feed(&mut store, maya, &options(salad.clone(), FeedMode::Generative, 8));
    for card in &second.cards {
        if card.reason.kind == "relaxed" {
            continue;
        }
        assert_eq!(card.recipe.analysis.dish_type, "salad", "{}", card.recipe.title);
    }
    assert_ne!(first.cards[0].recipe.id, second.cards[0].recipe.id);
}

#[test]
fn impossible_filters_still_return_three_labelled_near_matches() {
    // A one-minute, high-protein, low-fat, nut-free-ish grill is essentially
    // unsatisfiable for this grammar. Exact cards must still honour the
    // filters, but the feed is guaranteed to return at least three results:
    // the extras are explicitly labelled near matches.
    let mut store = Store::seed();
    let maya = store.user_index("u-maya").expect("preset");
    let filters = Filters {
        diet: "vegan".to_string(),
        dish: "grill".to_string(),
        max_time: 1,
        max_kcal: 120,
        max_fat: 1,
        min_protein: 55,
        ..Default::default()
    };
    let feed = recommend::feed(&mut store, maya, &options(filters.clone(), FeedMode::Generative, 77));
    assert!(
        feed.cards.len() >= 3,
        "expected the minimum results safety net, got {}",
        feed.cards.len()
    );
    assert!(feed.debug.relaxed_count >= 1);
    assert_eq!(feed.debug.exact_count + feed.debug.relaxed_count, feed.cards.len());

    let mut relaxed = 0usize;
    for card in &feed.cards {
        if card.reason.kind == "relaxed" {
            relaxed += 1;
            assert!(card.reason.text.contains("Near match"));
        } else {
            assert!(filters.matches(&card.recipe), "{} leaked", card.recipe.title);
        }
    }
    assert_eq!(relaxed, feed.debug.relaxed_count);
    assert!(feed.debug.note.contains("near match"));
}

#[test]
fn seed_corpus_is_grounded_in_the_real_recipe_slice() {
    let store = Store::seed();
    let seeds: Vec<_> = store
        .recipes
        .iter()
        .filter(|recipe| recipe.origin == Origin::Seed)
        .collect();
    assert!(
        seeds.len() >= 500,
        "expected the real grounding corpus, found {} seeds",
        seeds.len()
    );
    for recipe in &seeds {
        assert!(!recipe.ingredients.is_empty(), "{} has no ingredients", recipe.title);
        assert!(!recipe.steps.is_empty(), "{} has no steps", recipe.title);
        assert!(!recipe.source.is_empty(), "{} lacks provenance", recipe.title);
        assert!(!recipe.analysis.dish_type.is_empty());
    }
    assert!(
        simmer_engine::real::pair_support("garlic", "oliveoil") > 0,
        "grounding graph should know garlic + olive oil co-occur"
    );
}
