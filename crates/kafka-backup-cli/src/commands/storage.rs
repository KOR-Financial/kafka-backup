use anyhow::Result;
use kafka_backup_core::storage::{
    create_backend, FilesystemBackend, StorageBackend, StorageBackendConfig,
};
use std::path::PathBuf;
use std::sync::Arc;

pub fn open_storage(path: &str) -> Result<Arc<dyn StorageBackend>> {
    if path.contains("://") {
        let config = StorageBackendConfig::from_url(path)?;
        Ok(create_backend(&config)?)
    } else {
        Ok(Arc::new(FilesystemBackend::new(PathBuf::from(path))))
    }
}
