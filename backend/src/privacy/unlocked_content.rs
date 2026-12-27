use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use super::content_key::ContentKey;
use crate::accounts::user::UserId;

const TIME_UNTIL_LOCKED: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Default)]
pub struct UnlockedContent(Arc<Mutex<HashMap<UserId, UnlockedKey>>>);

struct UnlockedKey {
    key: ContentKey,
    last_used_at: Instant,
}

impl UnlockedContent {
    pub fn remember(&self, key: ContentKey) {
        let unlocked_key = UnlockedKey {
            last_used_at: Instant::now(),
            key,
        };
        self.keys().insert(unlocked_key.key.owner, unlocked_key);
    }

    pub fn forget(&self, user_id: UserId) {
        self.keys().remove(&user_id);
    }

    pub fn list_keys(&self) -> Vec<ContentKey> {
        let mut keys = self.keys();
        keys.retain(|_, unlocked_key| unlocked_key.last_used_at.elapsed() < TIME_UNTIL_LOCKED);
        keys.values()
            .map(|unlocked_key| unlocked_key.key.clone())
            .collect()
    }

    fn keys(&self) -> MutexGuard<'_, HashMap<UserId, UnlockedKey>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
