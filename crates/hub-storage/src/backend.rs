use crate::models::PersistedHubState;

pub trait StorageBackend {
    fn load_state(&self) -> PersistedHubState;
    fn save_state(&self, state: &PersistedHubState) -> Result<(), String>;
}
