use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::analysis;
use crate::api_types::{Stats, UserSummary};
use crate::domain::{Interest, Origin, Recipe, User};
use crate::filters::Filters;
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
    /// Upload ids in publish order (newest last).
    #[serde(default)]
    pub uploads: Vec<String>,
    /// Persisted login tokens (token -> user id) so sessions survive restarts.
    #[serde(default)]
    pub sessions: HashMap<String, String>,
    #[serde(default)]
    pub session_counter: u64,
}

pub struct Store {
    pub tags: Vec<TagInfo>,
    pub tag_index: HashMap<String, usize>,
    pub users: Vec<User>,
    pub recipes: Vec<Recipe>,
    /// Upload ids in publish order (newest last).
    pub uploads: Vec<String>,
    /// Login tokens (token -> user id).
    pub sessions: HashMap<String, String>,
    pub session_counter: u64,
    pub idf: Vec<f32>,
    pub created: u64,
}

const SNAPSHOT_VERSION: u32 = 2;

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
            uploads: Vec::new(),
            sessions: HashMap::new(),
            session_counter: 0,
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
        // Older snapshots predate dish/macro analysis; backfill it so every
        // recipe the UI receives has the same shape.
        let recipes: Vec<Recipe> = snapshot
            .recipes
            .into_iter()
            .map(|mut recipe| {
                if recipe.analysis.is_empty() {
                    recipe.analysis = analysis::analyze(&recipe);
                }
                recipe
            })
            .collect();
        let mut uploads = snapshot.uploads;
        if uploads.is_empty() {
            uploads = recipes
                .iter()
                .filter(|r| r.origin == Origin::Uploaded)
                .map(|r| r.id.clone())
                .collect();
        }
        let mut store = Store {
            tags,
            tag_index,
            users: snapshot.users,
            recipes,
            uploads,
            sessions: snapshot.sessions,
            session_counter: snapshot.session_counter,
            idf: Vec::new(),
            created: snapshot.created,
        };
        store.recompute_idf();
        store
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: SNAPSHOT_VERSION,
            created: self.created,
            users: self.users.clone(),
            recipes: self.recipes.clone(),
            uploads: self.uploads.clone(),
            sessions: self.sessions.clone(),
            session_counter: self.session_counter,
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

    /// Resolve a login identifier: exact id, case-insensitive name, or a
    /// slug of the name ("Nia Osei" / "nia-osei").
    pub fn find_user(&self, identifier: &str) -> Option<usize> {
        let needle = identifier.trim().to_lowercase();
        if needle.is_empty() {
            return None;
        }
        if let Some(idx) = self.user_index(identifier.trim()) {
            return Some(idx);
        }
        self.users.iter().position(|u| {
            let name = u.name.to_lowercase();
            name == needle || slug(&name) == slug(&needle)
        })
    }

    /// Create a passwordless session token for a user. `entropy` should come
    /// from a clock or other runtime source; the counter keeps tokens distinct.
    pub fn issue_session(&mut self, idx: usize, entropy: u64) -> String {
        self.session_counter += 1;
        let user_id = self.users[idx].id.clone();
        let token = format!(
            "{:016x}{:016x}",
            entropy ^ self.session_counter.wrapping_mul(0x9E37_79B9_7F4A_7C15),
            hash_str(&format!("{}:{}", user_id, self.session_counter))
        );
        self.sessions.insert(token.clone(), user_id);
        token
    }

    pub fn user_for_token(&self, token: &str) -> Option<usize> {
        let user_id = self.sessions.get(token)?;
        self.user_index(user_id)
    }

    pub fn logout(&mut self, token: &str) {
        self.sessions.remove(token);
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
            generated: self
                .recipes
                .iter()
                .filter(|r| r.origin == Origin::Generated)
                .count(),
            uploaded: self
                .recipes
                .iter()
                .filter(|r| r.origin == Origin::Uploaded)
                .count(),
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
        self.add_user_with_bio(name, interests, "A custom profile built in the demo.")
    }

    pub fn add_user_with_bio(&mut self, name: &str, interests: Vec<Interest>, bio: &str) -> User {
        self.created += 1;
        let interests = self.normalize_interests(interests);
        let user = User {
            id: format!("u-custom-{:03}", self.created),
            name: if name.trim().is_empty() {
                "New cook".to_string()
            } else {
                name.trim().chars().take(40).collect()
            },
            bio: bio.to_string(),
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

    pub fn next_upload_id(&self, author: &str) -> String {
        let count = self
            .recipes
            .iter()
            .filter(|r| r.origin == Origin::Uploaded && r.author == author)
            .count();
        format!("up-{}-{}", author, count + 1)
    }

    pub fn add_upload(&mut self, recipe: Recipe) {
        self.uploads.push(recipe.id.clone());
        self.recipes.push(recipe);
    }

    /// Newest community recipes: user uploads first (reverse publish order),
    /// then seed recipes, filtered by the caller's filters.
    pub fn community(&self, filters: &Filters, limit: usize) -> Vec<Recipe> {
        let mut out: Vec<Recipe> = Vec::new();
        for id in self.uploads.iter().rev() {
            if let Some(recipe) = self.recipe_by_id(id) {
                if filters.matches(recipe) {
                    out.push(recipe.clone());
                }
            }
            if out.len() >= limit {
                return out;
            }
        }
        for recipe in &self.recipes {
            if recipe.origin == Origin::Seed && filters.matches(recipe) {
                out.push(recipe.clone());
            }
            if out.len() >= limit {
                break;
            }
        }
        out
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

fn hash_str(value: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn slug(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_users_by_id_name_or_slug() {
        let store = Store::seed();
        assert_eq!(store.find_user("u-nia"), store.user_index("u-nia"));
        assert_eq!(store.find_user("Nia Osei"), store.user_index("u-nia"));
        assert_eq!(store.find_user("nia-osei"), store.user_index("u-nia"));
        assert!(store.find_user("nobody at all").is_none());
    }
}
