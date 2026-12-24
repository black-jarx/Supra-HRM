use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

use supra_core::{Result, SupraError};

/// Content-addressed local blob store stored under `<data_dir>/blobs/<sha256>`.
pub struct BlobStore {
    root: PathBuf,
}

impl BlobStore {
    pub fn new(data_dir: impl AsRef<Path>) -> Result<Self> {
        let root = data_dir.as_ref().join("blobs");
        std::fs::create_dir_all(&root).map_err(|e| SupraError::Io(e.to_string()))?;
        Ok(Self { root })
    }

    pub fn put_bytes(&self, data: &[u8]) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let hash = hex::encode(hasher.finalize());
        let dest = self.root.join(&hash);
        if !dest.exists() {
            std::fs::write(&dest, data).map_err(|e| SupraError::Io(e.to_string()))?;
        }
        Ok(hash)
    }

    pub fn get_bytes(&self, hash: &str) -> Result<Vec<u8>> {
        let path = self.blob_path(hash)?;
        std::fs::read(&path).map_err(|e| SupraError::Io(e.to_string()))
    }

    pub fn blob_path(&self, hash: &str) -> Result<PathBuf> {
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(SupraError::Validation {
                field: "blob_hash".into(),
                message: "invalid SHA-256 blob hash".into(),
            });
        }
        Ok(self.root.join(hash))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_content_addressed_blob() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlobStore::new(dir.path()).unwrap();
        let h1 = store.put_bytes(b"Supra HRM Policy PDF").unwrap();
        let h2 = store.put_bytes(b"Supra HRM Policy PDF").unwrap();
        assert_eq!(h1, h2);
        assert_eq!(store.get_bytes(&h1).unwrap(), b"Supra HRM Policy PDF");
    }
}
