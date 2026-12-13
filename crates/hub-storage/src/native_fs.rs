use crate::backend::StorageBackend;
use crate::models::PersistedHubState;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct NativeFileStorage {
    path: PathBuf,
}

impl NativeFileStorage {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn default_app_path() -> Self {
        let base = std::env::var_os("MINI_GAMES_HUB_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| {
                    let mut p = PathBuf::from(h);
                    #[cfg(target_os = "macos")]
                    {
                        p.push("Library");
                        p.push("Application Support");
                        p.push("MiniGamesHub");
                    }
                    #[cfg(not(target_os = "macos"))]
                    {
                        p.push(".mini_games_hub");
                    }
                    p
                })
            })
            .unwrap_or_else(std::env::temp_dir);
        Self {
            path: base.join("hub_state.json"),
        }
    }
}

impl StorageBackend for NativeFileStorage {
    fn load_state(&self) -> PersistedHubState {
        match fs::read_to_string(&self.path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => PersistedHubState::default(),
        }
    }

    fn save_state(&self, state: &PersistedHubState) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_roundtrip_persists_randomizer_and_scores() {
        let dir = std::env::temp_dir().join(format!("mgh_test_{}", std::process::id()));
        let store = NativeFileStorage::new(dir.join("hub_state.json"));
        let mut st = PersistedHubState::default();
        st.randomizer.record_played(42);
        st.record_score(42, 990);
        store.save_state(&st).expect("save succeeds");
        let loaded = store.load_state();
        assert_eq!(loaded, st);
        let _ = fs::remove_dir_all(&dir);
    }
}
