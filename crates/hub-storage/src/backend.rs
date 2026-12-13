use crate::models::PersistedHubState;

pub trait StorageBackend {
    fn load_state(&self) -> PersistedHubState;
    fn save_state(&self, state: &PersistedHubState) -> Result<(), String>;
    fn clear_history(&self) -> Result<(), String> {
        let mut st = self.load_state();
        st.randomizer.clear();
        self.save_state(&st)
    }
}
