use crate::backend::StorageBackend;
use crate::models::{PersistedHubState, STORAGE_KEY};

#[derive(Debug, Default, Clone)]
pub struct WebLocalStorage;

impl StorageBackend for WebLocalStorage {
    fn load_state(&self) -> PersistedHubState {
        let Some(window) = web_sys::window() else {
            return PersistedHubState::default();
        };
        let Ok(Some(storage)) = window.local_storage() else {
            return PersistedHubState::default();
        };
        let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
            return PersistedHubState::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    fn save_state(&self, state: &PersistedHubState) -> Result<(), String> {
        let window = web_sys::window().ok_or_else(|| "window unavailable".to_string())?;
        let storage = window
            .local_storage()
            .map_err(|_| "localStorage access error".to_string())?
            .ok_or_else(|| "localStorage unavailable".to_string())?;
        let json = serde_json::to_string(state).map_err(|e| e.to_string())?;
        storage
            .set_item(STORAGE_KEY, &json)
            .map_err(|_| "localStorage write failed".to_string())
    }
}
