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
                        p.push("WebGPUArcade");
                    }
                    #[cfg(not(target_os = "macos"))]
                    {
                        p.push(".webgpu_arcade");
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
    use crate::models::STORAGE_KEY;

    #[test]
    fn storage_key_is_v2() {
        assert_eq!(STORAGE_KEY, "webgpu_arcade_hub_v2");
    }

    #[test]
    fn atomic_roundtrip_persists_locale_muted_signed_scores_and_play_counts() {
        let dir = std::env::temp_dir().join(format!("wga_storage_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = NativeFileStorage::new(dir.join("hub_state.json"));

        let mut st = PersistedHubState::default();
        st.set_locale(Some("hi"));
        st.set_muted(true);
        st.record_score("hungry-hole", -45);
        st.record_score("hungry-hole", -20);
        st.record_score("hungry-hole", -60);
        st.record_score("fish-evolution", -15);
        st.record_score("neon-prism", 1250);
        st.record_score("neon-prism", 800);
        st.increment_play_count("hungry-hole");
        st.increment_play_count("hungry-hole");
        st.increment_play_count("fish-evolution");

        assert_eq!(st.best_score("hungry-hole"), Some(-20));
        assert_eq!(st.best_score("fish-evolution"), Some(-15));
        assert_eq!(st.best_score("neon-prism"), Some(1250));
        assert_eq!(st.best_score("missing"), None);

        store.save_state(&st).expect("save succeeds");
        let loaded = store.load_state();
        assert_eq!(loaded, st);
        assert_eq!(loaded.locale.as_deref(), Some("hi"));
        assert!(loaded.muted);
        assert_eq!(loaded.best_scores.get("hungry-hole"), Some(&-20));
        assert_eq!(loaded.best_scores.get("fish-evolution"), Some(&-15));
        assert_eq!(loaded.best_scores.get("neon-prism"), Some(&1250));
        assert_eq!(loaded.play_counts.get("hungry-hole"), Some(&2));
        assert_eq!(loaded.play_counts.get("fish-evolution"), Some(&1));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn partial_json_uses_serde_defaults() {
        let dir =
            std::env::temp_dir().join(format!("wga_storage_partial_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub_state.json");
        fs::write(&path, r#"{"best_scores":{"fish-evolution":-10}}"#).unwrap();

        let store = NativeFileStorage::new(path);
        let loaded = store.load_state();
        assert_eq!(loaded.locale, None);
        assert!(!loaded.muted);
        assert_eq!(loaded.best_scores.get("fish-evolution"), Some(&-10));
        assert!(loaded.play_counts.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
