//! The bucket port on R2.
//!
//! The two conditional writes are R2's own: a write on the condition that
//! no version of the object matches, and a write on the condition that the
//! version is the one that was read. For both, R2 answers with nothing when
//! the condition does not hold.
//!
//! What the port promises is written as checks in `teigdeig-port-contracts`.
//! The probe Worker asks this adapter for all of it in the local runtime;
//! what it found is recorded on the validation page of the documentation.

use teigdeig_app::ports::{
    Bucket, BucketError, Created, MAX_READ_BYTES, NewObject, ObjectInfo, Replaced, StoredObject,
};
use teigdeig_core::digest::Sha256;
use worker::{Conditional, Env, HttpMetadata, Object};

/// An R2 bucket.
pub struct Published(worker::Bucket);

fn failed(error: &worker::Error) -> BucketError {
    BucketError(error.to_string())
}

fn info(object: &Object) -> ObjectInfo {
    let sha256 = object
        .checksum()
        .sha256
        .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
        .map(Sha256::from_bytes);
    ObjectInfo {
        etag: object.etag(),
        bytes: object.size(),
        sha256,
    }
}

/// The condition of a write: the version that the object must have, or
/// that it must have no version at all.
enum Only<'a> {
    IfAbsent,
    IfVersion(&'a str),
}

impl Published {
    /// Finds the bucket that is bound under a name. `None` when the Worker
    /// has no such binding.
    #[must_use]
    pub fn bound(env: &Env, binding: &str) -> Option<Self> {
        env.bucket(binding).ok().map(Self)
    }

    /// Writes an object under a condition. `false` says that the condition
    /// did not hold and nothing was written.
    async fn put(
        &self,
        key: &str,
        object: NewObject<'_>,
        only: Only<'_>,
    ) -> Result<bool, BucketError> {
        let condition = match only {
            Only::IfAbsent => Conditional {
                etag_matches: None,
                etag_does_not_match: Some("*".to_owned()),
                uploaded_before: None,
                uploaded_after: None,
            },
            Only::IfVersion(etag) => Conditional {
                etag_matches: Some(etag.to_owned()),
                etag_does_not_match: None,
                uploaded_before: None,
                uploaded_after: None,
            },
        };
        let metadata = HttpMetadata {
            content_type: Some(object.content_type.to_owned()),
            ..HttpMetadata::default()
        };
        let stored = self
            .0
            .put(key, object.body.to_vec())
            .only_if(condition)
            .sha256(object.sha256.as_bytes().to_vec())
            .http_metadata(metadata)
            .execute()
            .await
            .map_err(|error| failed(&error))?;
        Ok(stored.is_some())
    }
}

impl Bucket for Published {
    async fn head(&self, key: &str) -> Result<Option<ObjectInfo>, BucketError> {
        let object = self.0.head(key).await.map_err(|error| failed(&error))?;
        Ok(object.as_ref().map(info))
    }

    async fn get(&self, key: &str) -> Result<Option<StoredObject>, BucketError> {
        let Some(object) = self
            .0
            .get(key)
            .execute()
            .await
            .map_err(|error| failed(&error))?
        else {
            return Ok(None);
        };
        let info = info(&object);
        if info.bytes > MAX_READ_BYTES {
            return Err(BucketError(format!(
                "the object {key} is too large to read"
            )));
        }
        let body = object
            .body()
            .ok_or_else(|| BucketError(format!("the object {key} has no body")))?;
        let body = body.bytes().await.map_err(|error| failed(&error))?;
        Ok(Some(StoredObject { info, body }))
    }

    async fn create(&self, key: &str, object: NewObject<'_>) -> Result<Created, BucketError> {
        let stored = self.put(key, object, Only::IfAbsent).await?;
        Ok(if stored {
            Created::Stored
        } else {
            Created::AlreadyExists
        })
    }

    async fn replace(
        &self,
        key: &str,
        expected_etag: &str,
        object: NewObject<'_>,
    ) -> Result<Replaced, BucketError> {
        let stored = self
            .put(key, object, Only::IfVersion(expected_etag))
            .await?;
        Ok(if stored {
            Replaced::Stored
        } else {
            Replaced::Conflict
        })
    }
}
