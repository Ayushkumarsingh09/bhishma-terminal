//! S3-compatible object storage (ADR-0004). MinIO when configured; local fallback otherwise.

use std::path::PathBuf;

use bytes::Bytes;
use object_store::local::LocalFileSystem;
use object_store::path::Path as ObjPath;
use object_store::{ObjectStore, PutPayload};
use tracing::{info, warn};

use crate::error::{AppError, AppResult};

#[derive(Clone)]
pub struct ObjectStoreHandle {
    backend: Backend,
    pub backend_name: String,
}

#[derive(Clone)]
enum Backend {
    Local(std::sync::Arc<LocalFileSystem>),
    S3(std::sync::Arc<dyn ObjectStore>),
}

impl ObjectStoreHandle {
    pub fn from_env() -> Self {
        let endpoint = std::env::var("BHISHMA_S3_ENDPOINT").ok().filter(|s| !s.is_empty());
        let access = std::env::var("BHISHMA_S3_ACCESS_KEY")
            .or_else(|_| std::env::var("MINIO_ROOT_USER"))
            .unwrap_or_else(|_| "bhishma".into());
        let secret = std::env::var("BHISHMA_S3_SECRET_KEY")
            .or_else(|_| std::env::var("MINIO_ROOT_PASSWORD"))
            .unwrap_or_else(|_| "bhishma-minio-dev".into());
        let bucket = std::env::var("BHISHMA_S3_BUCKET").unwrap_or_else(|_| "filings".into());

        if let Some(endpoint) = endpoint {
            match build_s3(&endpoint, &access, &secret, &bucket) {
                Ok(store) => {
                    info!(%endpoint, %bucket, "object store: S3/MinIO");
                    return Self {
                        backend: Backend::S3(store),
                        backend_name: format!("s3:{bucket}"),
                    };
                }
                Err(err) => warn!(error = %err, "S3 object store init failed; using local fallback"),
            }
        }

        let root = std::env::var("BHISHMA_OBJECT_STORE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data/object-store"));
        let _ = std::fs::create_dir_all(&root);
        let local = LocalFileSystem::new_with_prefix(&root).expect("local object store");
        info!(path = %root.display(), "object store: local filesystem");
        Self {
            backend: Backend::Local(std::sync::Arc::new(local)),
            backend_name: format!("local:{}", root.display()),
        }
    }

    pub async fn put_bytes(&self, key: &str, bytes: Vec<u8>) -> AppResult<()> {
        let path = ObjPath::from(key);
        let payload = PutPayload::from(Bytes::from(bytes));
        match &self.backend {
            Backend::Local(store) => store
                .put(&path, payload)
                .await
                .map_err(|e| AppError::internal(format!("local put failed: {e}")))?,
            Backend::S3(store) => store
                .put(&path, payload)
                .await
                .map_err(|e| AppError::internal(format!("s3 put failed: {e}")))?,
        };
        Ok(())
    }

    pub async fn get_bytes(&self, key: &str) -> AppResult<Vec<u8>> {
        let path = ObjPath::from(key);
        let result = match &self.backend {
            Backend::Local(store) => store.get(&path).await,
            Backend::S3(store) => store.get(&path).await,
        }
        .map_err(|e| AppError::not_found(format!("object not found: {e}")))?;
        let bytes = result
            .bytes()
            .await
            .map_err(|e| AppError::internal(format!("object read failed: {e}")))?;
        Ok(bytes.to_vec())
    }
}

fn build_s3(
    endpoint: &str,
    access: &str,
    secret: &str,
    bucket: &str,
) -> Result<std::sync::Arc<dyn ObjectStore>, object_store::Error> {
    use object_store::aws::AmazonS3Builder;
    let store = AmazonS3Builder::new()
        .with_endpoint(endpoint)
        .with_access_key_id(access)
        .with_secret_access_key(secret)
        .with_bucket_name(bucket)
        .with_region("us-east-1")
        .with_allow_http(true)
        .build()?;
    Ok(std::sync::Arc::new(store))
}
