pub mod backend;
pub mod models;

#[cfg(target_arch = "wasm32")]
pub mod web_storage;

#[cfg(not(target_arch = "wasm32"))]
pub mod native_fs;

pub use backend::StorageBackend;
pub use models::{PersistedHubState, RandomizerHistory};

#[cfg(target_arch = "wasm32")]
pub fn default_storage() -> Box<dyn StorageBackend> {
    Box::new(web_storage::WebLocalStorage::default())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn default_storage() -> Box<dyn StorageBackend> {
    Box::new(native_fs::NativeFileStorage::default_app_path())
}
