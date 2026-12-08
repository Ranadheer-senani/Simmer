use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::api_types::{Stats, UserSummary};
use crate::domain::{Interest, Recipe, User};
use crate::seed;
use crate::taxonomy::{build_tags, TagInfo};

/// On-disk shape for the in-memory store. Caches (tag index, IDF) are rebuilt
/// on load so they cannot drift from the data.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub version: u32,
    pub created: u64,
    pub users: Vec<User>,
    pub recipes: Vec<Recipe>,
}

pub struct Store {
    pub tags: Vec<TagInfo>,
    pub tag_index: HashMap<String, usize>,
    pub users: Vec<User>,
    pub recipes: Vec<Recipe>,
    pub idf: Vec<f32>,
    pub created: u64,
}

impl Store {
    pub fn seed() -> Self {
        let tags = build_tags();
        let tag_index = tags
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id.clone(), i))
            .collect::<HashMap<_, _>>();
        let mut store = Store {
            tags,
            tag_index,
            users: Vec::new(),
            recipes: Vec::new(),
            idf: Vec::new(),
            created: 0,
        };
        seed::populate(&mut store);
        store.recompute_idf();
        store
    }

    pub fn from_snapshot(snapshot: Snapshot) -> Self {
        let tags = build_tags();
        let tag_index = tags
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id.clone(), i))
            .collect::<HashMap<_, _>>();
        let mut store = Store {
            tags,
            tag_index,
            users: snapshot.users,
            recipes: snapshot.recipes,
            idf: Vec::new(),
            created: snapshot.created,
        };
        store.recompute_idf();
        store
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            created: self.created,
            users: self.users.clone(),
            recipes: self.recipes.clone(),
        }
    }

    pub fn recompute_idf(&mut self) {
        let n = self.users.len().max(1) as f32;
        let mut df = vec![0.0f32; self.tags.len()];
        for user in &self.users {
            for interest in &user.interests {
                if interest.weight > 0.15 {
                    if let Some(&idx) = self.tag_index.get(&interest.tag) {
                        df[idx] += 1.0;
                    }
                }
            }
        }
        self.idf = df
            .iter()
            .map(|d| (1.0 + (n + 1.0) / (d + 0.5)).ln())
            .map(|v| v.clamp(1.0, 6.0))
            .collect();
    }

    pub fn user_index(&self, id: &str) -> Option<usize> {
        self.users.iter().position(|u| u.id == id)
    }

    pub fn summary(&self, idx: usize) -> UserSummary {
        let u = &self.users[idx];
        UserSummary {
            id: u.id.clone(),
            name: u.name.clone(),
            bio: u.bio.clone(),
            interest_count: u.interests.len(),
            like_count: u.liked.len(),
            preset: u.preset,
        }
    }

    pub fn summaries(&self) -> Vec<UserSummary> {
        (0..self.users.len()).map(|i| self.summary(i)).collect()
    }

    pub fn stats(&self) -> Stats {
        Stats {
            users: self.users.len(),
            recipes: self.recipes.len(),
            generated: self.recipes.iter().filter(|r| r.origin == crate::domain::Origin::Generated).count(),
            likes: self.users.iter().map(|u| u.liked.len()).sum(),
            tags: self.tags.len(),
        }
    }

    pub fn profile(&self, idx: usize) -> HashMap<String, f32> {
        let mut map = HashMap::new();
        for i in &self.users[idx].interests {
            map.insert(i.tag.clone(), i.weight);
        }
        map
    }

    pub fn tag_label(&self, id: &str) -> String {
        self.tags
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.label.clone())
            .unwrap_or_else(|| id.to_string())
    }

    pub fn top_interest_labels(&self, idx: usize, n: usize) -> Vec<String> {
        let mut tags: Vec<&Interest> = self.users[idx].interests.iter().collect();
        tags.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(std::cmp::Ordering::Equal));
        tags.into_iter()
            .take(n)
            .map(|i| self.tag_label(&i.tag))
            .collect()
    }

    pub fn normalize_interests(&self, interests: Vec<Interest>) -> Vec<Interest> {
        let mut out: Vec<Interest> = Vec::new();
        for i in interests {
            if !self.tag_index.contains_key(&i.tag) {
                continue;
            }
            let weight = i.weight.clamp(0.15, 1.0);
            if let Some(existing) = out.iter_mut().find(|x| x.tag == i.tag) {
                existing.weight = existing.weight.max(weight);
            } else {
                out.push(Interest {
                    tag: i.tag,
                    weight,
                });
            }
        }
        out.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(std::cmp::Ordering::Equal));
        out
    }

    pub fn add_user(&mut self, name: &str, interests: Vec<Interest>) -> User {
        self.created += 1;
        let interests = self.normalize_interests(interests);
        let user = User {
            id: format!("u-custom-{:03}", self.created),
            name: if name.trim().is_empty() {
                "New cook".to_string()
            } else {
                name.trim().to_string()
            },
            bio: "A custom profile built in the demo.".to_string(),
            interests,
            liked: Vec::new(),
            preset: false,
        };
        self.users.push(user.clone());
        self.recompute_idf();
        user
    }

    pub fn update_interests(&mut self, idx: usize, interests: Vec<Interest>) -> bool {
        let normalized = self.normalize_interests(interests);
        self.users[idx].interests = normalized;
        self.recompute_idf();
        true
    }

    pub fn toggle_like(&mut self, idx: usize, item_id: &str, liked: bool) -> bool {
        if !self.recipes.iter().any(|r| r.id == item_id) {
            return false;
        }
        let user = &mut self.users[idx];
        let currently = user.liked.iter().any(|id| id == item_id);
        if liked && !currently {
            user.liked.push(item_id.to_string());
        } else if !liked && currently {
            user.liked.retain(|id| id != item_id);
        }
        true
    }

    pub fn recipe_index(&self) -> HashMap<&str, usize> {
        self.recipes
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id.as_str(), i))
            .collect()
    }

    pub fn recipe_by_id(&self, id: &str) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.id == id)
    }
}
