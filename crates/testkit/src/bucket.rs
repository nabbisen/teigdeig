//! The bucket port in memory.
//!
//! The double keeps what was observed of R2 in the local runtime, and what
//! the publication relies on:
//!
//! - A write with a digest is refused when the bytes do not have it.
//! - `create` writes only when there is no object under the key.
//! - `replace` writes only when the object under the key has the expected
//!   version, and never when there is no object.
//! - The version of an object is a digest of its bytes, as R2's is: the
//!   same bytes have the same version. A design that needs versions to
//!   differ has to make the bytes differ.
//! - An object of more than the port reads is not read.
//!
//! This stand-in is held to the promises of the port, which the adapter to
//! R2 is held to as well: see the module `contracts`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use teigdeig_app::ports::{
    Bucket, BucketError, Created, MAX_READ_BYTES, NewObject, ObjectInfo, Replaced, StoredObject,
};
use teigdeig_core::digest::Sha256;
use teigdeig_delivery::{PublishedReader, ReadError};
use teigdeig_port_contracts::bucket::PastThePort;

use crate::faults::{Decision, Faults};

#[cfg(test)]
mod tests;

/// Something that a test runs in the middle of a call.
type Hook = Box<dyn FnOnce()>;

/// A call that a test can hold up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// A read of an object with its bytes.
    Get,
    /// A conditional replacement.
    Replace,
}

/// What is under a key: the bytes, and the digest that the bucket verified
/// when they were written, if they were written with one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stored {
    body: Vec<u8>,
    sha256: Option<Sha256>,
}

/// A bucket in memory.
pub struct MemoryBucket {
    objects: RefCell<BTreeMap<String, Stored>>,
    faults: Rc<Faults>,
    hooks: RefCell<Vec<(Held, String, Hook)>>,
}

fn version(body: &[u8]) -> String {
    Sha256::of(body).to_string().chars().take(32).collect()
}

fn info(stored: &Stored) -> ObjectInfo {
    ObjectInfo {
        etag: version(&stored.body),
        bytes: u64::try_from(stored.body.len()).unwrap_or(u64::MAX),
        sha256: stored.sha256,
    }
}

fn failed(call: &str) -> BucketError {
    BucketError(format!("{call}: a failure that the test asked for"))
}

impl MemoryBucket {
    /// An empty bucket that counts its calls in `faults`.
    #[must_use]
    pub fn new(faults: Rc<Faults>) -> Self {
        Self {
            objects: RefCell::default(),
            faults,
            hooks: RefCell::default(),
        }
    }

    /// Everything in the bucket, by key.
    pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        self.objects
            .borrow()
            .iter()
            .map(|(key, stored)| (key.clone(), stored.body.clone()))
            .collect()
    }

    /// The bytes under a key, without counting a call.
    pub fn peek(&self, key: &str) -> Option<Vec<u8>> {
        self.objects
            .borrow()
            .get(key)
            .map(|stored| stored.body.clone())
    }

    /// Puts bytes under a key without any condition, as nothing in the
    /// product can: for tests that damage the bucket on purpose. The
    /// object is written as a careful writer would write it, with the
    /// digest of its bytes; `None` removes the object.
    pub fn tamper(&self, key: &str, body: Option<Vec<u8>>) {
        let mut objects = self.objects.borrow_mut();
        match body {
            Some(body) => {
                let sha256 = Some(Sha256::of(&body));
                objects.insert(key.to_owned(), Stored { body, sha256 })
            }
            None => objects.remove(key),
        };
    }

    /// Puts bytes under a key as a writer does that gives no digest: the
    /// bucket then has none to report, whatever the bytes are.
    pub fn tamper_without_digest(&self, key: &str, body: Vec<u8>) {
        self.objects
            .borrow_mut()
            .insert(key.to_owned(), Stored { body, sha256: None });
    }

    /// Runs `hook` inside the next call of this kind on this key, after the
    /// caller made the call and before the bucket acts on it. This is how a
    /// test holds a writer up: whatever the hook does happens while the
    /// writer is on its way to the bucket.
    pub fn before_next(&self, call: Held, key: &str, hook: impl FnOnce() + 'static) {
        self.hooks
            .borrow_mut()
            .push((call, key.to_owned(), Box::new(hook)));
    }

    fn hold(&self, call: Held, key: &str) {
        let found = {
            let mut hooks = self.hooks.borrow_mut();
            hooks
                .iter()
                .position(|(held, held_key, _)| *held == call && held_key == key)
                .map(|index| hooks.remove(index))
        };
        // The hook runs with nothing borrowed: it may use the bucket.
        if let Some((_, _, hook)) = found {
            hook();
        }
    }

    fn store(&self, key: &str, object: NewObject<'_>) -> Result<(), BucketError> {
        if Sha256::of(object.body) != object.sha256 {
            return Err(BucketError("the digest does not match the bytes".into()));
        }
        self.objects.borrow_mut().insert(
            key.to_owned(),
            Stored {
                body: object.body.to_vec(),
                sha256: Some(object.sha256),
            },
        );
        Ok(())
    }
}

impl Bucket for MemoryBucket {
    async fn head(&self, key: &str) -> Result<Option<ObjectInfo>, BucketError> {
        match self.faults.enter("bucket.head") {
            Decision::Proceed => Ok(self.objects.borrow().get(key).map(info)),
            Decision::FailBefore | Decision::FailAfter => Err(failed("head")),
        }
    }

    async fn get(&self, key: &str) -> Result<Option<StoredObject>, BucketError> {
        let decision = self.faults.enter("bucket.get");
        if decision == Decision::Proceed {
            self.hold(Held::Get, key);
        }
        if decision != Decision::Proceed {
            return Err(failed("get"));
        }
        let objects = self.objects.borrow();
        let Some(stored) = objects.get(key) else {
            return Ok(None);
        };
        let info = info(stored);
        if info.bytes > MAX_READ_BYTES {
            return Err(BucketError(format!(
                "the object {key} is too large to read"
            )));
        }
        Ok(Some(StoredObject {
            info,
            body: stored.body.clone(),
        }))
    }

    async fn create(&self, key: &str, object: NewObject<'_>) -> Result<Created, BucketError> {
        let decision = self.faults.enter("bucket.create");
        if decision == Decision::FailBefore {
            return Err(failed("create"));
        }
        let created = if self.objects.borrow().contains_key(key) {
            Created::AlreadyExists
        } else {
            self.store(key, object)?;
            Created::Stored
        };
        if decision == Decision::FailAfter {
            Err(failed("create"))
        } else {
            Ok(created)
        }
    }

    async fn replace(
        &self,
        key: &str,
        expected_etag: &str,
        object: NewObject<'_>,
    ) -> Result<Replaced, BucketError> {
        let decision = self.faults.enter("bucket.replace");
        if decision == Decision::FailBefore {
            return Err(failed("replace"));
        }
        self.hold(Held::Replace, key);
        let current = self
            .objects
            .borrow()
            .get(key)
            .map(|stored| version(&stored.body));
        let replaced = if current.as_deref() == Some(expected_etag) {
            self.store(key, object)?;
            Replaced::Stored
        } else {
            Replaced::Conflict
        };
        if decision == Decision::FailAfter {
            Err(failed("replace"))
        } else {
            Ok(replaced)
        }
    }
}

/// The way past the port, for the contract of the port.
impl PastThePort for MemoryBucket {
    async fn put_without_digest(&self, key: &str, body: Vec<u8>) -> Result<(), String> {
        self.tamper_without_digest(key, body);
        Ok(())
    }

    async fn remove(&self, key: &str) -> Result<(), String> {
        self.tamper(key, None);
        Ok(())
    }
}

/// The public Worker reads the same bucket, through its own narrow port.
impl PublishedReader for MemoryBucket {
    async fn read(&self, key: &str) -> Result<Option<Vec<u8>>, ReadError> {
        Ok(self.peek(key))
    }
}
