//! Use cases of publication (decision record 0006).
//!
//! A publication is the only way from private to public. It is a state
//! machine whose every step is stored before the next begins and can be
//! repeated without harm:
//!
//! | State | What the step does | Why it can be repeated |
//! |---|---|---|
//! | requested | Nothing; the inputs were frozen with the request | — |
//! | validating | Measures the frozen inputs, then checks them against their schemas | It reads only |
//! | building | Makes the documents and the manifest, records the manifest's digest | Building is deterministic |
//! | uploading | Writes documents and manifest, each only if absent | Keys are digests and new identifiers |
//! | verifying | Confirms every object of the manifest in the bucket | It reads only |
//! | activating | Replaces the pointer on the condition of its version | The condition fails for a late writer |
//!
//! Two kinds of problem are kept apart. A fact about the content or about a
//! stored release — an invalid revision, a missing object — ends the
//! publication as *failed*, and the site serves what it served before. A
//! store that cannot be reached is an error of the request: the publication
//! stays where it is, and the same request, with the same key, continues it.
//!
//! A publication fails before `activating` only. From there on the pointer
//! of the site may name the release, and "failed" would be a lie about what
//! the public sees: a publication that is being activated is finished, by
//! repeating its request, and is neither failed nor given up. The code
//! keeps the two apart by type: the steps before activation can answer with
//! a failure, and the step of activation cannot.

use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::Value;
use teigdeig_core::authz::Permission;
use teigdeig_core::content;
use teigdeig_core::digest::Sha256;
use teigdeig_core::id::{PublicationId, ReleaseId, SiteId, TenantId};
use teigdeig_core::publication::{FailureCode, IdempotencyKey, PublicationKind, PublicationState};
use teigdeig_core::release::{ActiveRelease, MAX_DOCUMENTS, MAX_RELEASE_BYTES, Manifest, keys};
use teigdeig_core::render::{self, BuildError, BuiltDocument, ReadyEntry};

use crate::control::{read_pointer, site_of_session};
use crate::error::{AppError, Conflict};
use crate::list::Listed;
use crate::ports::{Bucket, NewObject, Ports, Replaced};
use crate::tenant_data::{
    FrozenInput, PublicationRecord, ReleaseRecord, TenantData, TenantSession,
};

/// How often the replacement of a pointer is tried again in one request
/// when the pointer changed between reading and writing.
const ACTIVATION_ATTEMPTS: usize = 3;

/// What a member asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicationRequest {
    /// Publish the content that is marked ready, as a new release.
    Publish,
    /// Serve an earlier release of the same site again.
    Reactivate(ReleaseId),
}

/// The publication of a request, and whether the request made it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestedPublication {
    /// The publication as it is after this call. A caller reads its state:
    /// it is published, or it failed, or — when somebody else moved it at
    /// the same moment more often than this call would follow — it is not
    /// finished, and the same request finishes it.
    pub publication: PublicationRecord,
    /// `true` when this call made the publication. `false` when it found
    /// it: the request was made before with the same key, and this call
    /// continued the publication or returned it as it is.
    pub made: bool,
}

/// A fact that ends a publication as failed.
struct Failure {
    code: FailureCode,
    detail: String,
}

impl Failure {
    fn new(code: FailureCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

/// What a step before activation found: the publication can go on, or it
/// failed.
type Checked<T> = Result<Result<T, Failure>, AppError>;

/// The frozen inputs as entries that are ready to build.
fn ready_entries(inputs: &[FrozenInput]) -> Result<Vec<ReadyEntry>, Failure> {
    let mut entries = Vec::with_capacity(inputs.len());
    for input in inputs {
        let place = format!("{}/{}", input.schema, input.slug);
        let invalid = |reason: String| {
            Failure::new(
                FailureCode::InvalidContent,
                format!("the entry {place}: {reason}"),
            )
        };
        let schema = content::find(input.schema.as_str(), input.schema_version)
            .ok_or_else(|| invalid("its schema is not known in this version".into()))?;
        let Ok(Value::Object(stored)) = serde_json::from_str::<Value>(&input.fields) else {
            return Err(invalid("its stored fields cannot be read".into()));
        };
        let fields = schema.validate(&stored).map_err(|problems| {
            let first = problems
                .iter()
                .next()
                .map(|(field, problem)| format!("{field}: {problem}"))
                .unwrap_or_default();
            invalid(first)
        })?;
        entries.push(ReadyEntry {
            schema: input.schema.clone(),
            schema_version: input.schema_version,
            slug: input.slug.clone(),
            fields,
        });
    }
    Ok(entries)
}

/// The documents and the manifest of a release.
struct Built {
    documents: Vec<BuiltDocument>,
    manifest: Vec<u8>,
    manifest_sha256: Sha256,
}

/// Builds the release of a publication from its frozen inputs. The result
/// depends on the inputs and on the publication's own record only, so
/// building again gives the same bytes.
fn build(
    tenant: TenantId,
    publication: &PublicationRecord,
    inputs: &[FrozenInput],
) -> Result<Built, Failure> {
    let entries = ready_entries(inputs)?;
    let documents = render::build(&entries).map_err(|error| {
        let code = match error {
            BuildError::TooManyDocuments { .. } => FailureCode::TooManyDocuments,
            BuildError::TooLarge { .. } => FailureCode::ReleaseTooLarge,
            BuildError::DuplicatePath(_) => FailureCode::InvalidContent,
        };
        Failure::new(code, error.to_string())
    })?;
    let references: BTreeMap<_, _> = documents
        .iter()
        .map(|document| (document.path.clone(), document.reference()))
        .collect();
    let manifest = Manifest::new(
        tenant,
        publication.site,
        publication.release,
        publication.requested_at,
        references,
    )
    .to_bytes();
    let manifest_sha256 = Sha256::of(&manifest);
    Ok(Built {
        documents,
        manifest,
        manifest_sha256,
    })
}

fn size_of(bytes: &[u8]) -> u64 {
    as_u64(bytes.len())
}

fn as_u64(number: usize) -> u64 {
    u64::try_from(number).unwrap_or(u64::MAX)
}

/// Whether an existing publication is what this request asks for.
fn same_request(existing: &PublicationRecord, request: PublicationRequest) -> bool {
    match request {
        PublicationRequest::Publish => existing.kind == PublicationKind::Publish,
        PublicationRequest::Reactivate(release) => {
            existing.kind == PublicationKind::Reactivate && existing.release == release
        }
    }
}

/// The work of one request on one publication.
struct Driver<'a, P: Ports> {
    ports: &'a P,
    data: TenantData<'a, P::Sql>,
    tenant: TenantId,
    /// The release of the publication, built at most once in a request.
    /// The inputs are frozen and building is deterministic, so what one
    /// step built is what the next step would build.
    built: Option<Rc<Built>>,
}

impl<'a, P: Ports> Driver<'a, P> {
    fn new(ports: &'a P, session: &TenantSession) -> Self {
        Self {
            ports,
            data: TenantData::open(ports, session),
            tenant: session.tenant(),
            built: None,
        }
    }

    /// The release of a publication, built from its frozen inputs.
    ///
    /// The inputs are measured before any of them is read: a publication
    /// that froze too many entries, or entries that are too large together,
    /// fails at the cost of one count.
    async fn release_of(&mut self, publication: &PublicationRecord) -> Checked<Rc<Built>> {
        if let Some(built) = &self.built {
            return Ok(Ok(Rc::clone(built)));
        }
        let totals = self.data.input_totals(publication.id).await?;
        // A release has one document for each input, and the index.
        if totals.inputs.saturating_add(1) > as_u64(MAX_DOCUMENTS) {
            return Ok(Err(Failure::new(
                FailureCode::TooManyDocuments,
                format!(
                    "the release would have more than {MAX_DOCUMENTS} documents: one for each \
                     entry that is marked ready, and the index"
                ),
            )));
        }
        // A document holds the fields of its entry as they are stored, so
        // the documents are at least as large as the fields.
        if totals.bytes > as_u64(MAX_RELEASE_BYTES) {
            return Ok(Err(Failure::new(
                FailureCode::ReleaseTooLarge,
                format!(
                    "the entries that are marked ready have {} bytes together, and a release \
                     may have {MAX_RELEASE_BYTES}",
                    totals.bytes
                ),
            )));
        }
        let inputs = self.data.inputs(publication.id, MAX_DOCUMENTS).await?;
        match build(self.tenant, publication, &inputs) {
            Ok(built) => {
                let built = Rc::new(built);
                self.built = Some(Rc::clone(&built));
                Ok(Ok(built))
            }
            Err(failure) => Ok(Err(failure)),
        }
    }

    /// The release that a publication activates: for a publish the manifest
    /// that it built, for a reactivation the release that was published
    /// before. `None` when the site has no such release.
    async fn target(
        &self,
        publication: &PublicationRecord,
    ) -> Result<Option<ActiveRelease>, AppError> {
        let (manifest_sha256, manifest_bytes) = match publication.kind {
            PublicationKind::Publish => publication.manifest.ok_or_else(|| {
                AppError::Corrupt("a publication passed building without a manifest".into())
            })?,
            PublicationKind::Reactivate => match self.data.release(publication.release).await? {
                Some(release) if release.site == publication.site => {
                    (release.manifest_sha256, release.manifest_bytes)
                }
                _ => return Ok(None),
            },
        };
        Ok(Some(ActiveRelease {
            release: publication.release,
            manifest_sha256,
            manifest_bytes,
        }))
    }

    /// Confirms a release in the bucket: its manifest by its digest, and
    /// every document that the manifest names by its size and by the digest
    /// that the bucket verified when the document was written.
    async fn verify(&self, site: SiteId, target: ActiveRelease) -> Checked<()> {
        let bucket = self.ports.published().open();
        let mismatch = |what: String| Ok(Err(Failure::new(FailureCode::IntegrityMismatch, what)));
        let Some(object) = bucket
            .get(&keys::manifest(self.tenant, site, target.release))
            .await?
        else {
            return mismatch("the manifest is missing".into());
        };
        if size_of(&object.body) != target.manifest_bytes
            || Sha256::of(&object.body) != target.manifest_sha256
        {
            return mismatch("the manifest is not the one that was built".into());
        }
        let Ok(manifest) = Manifest::from_bytes(&object.body) else {
            return mismatch("the manifest cannot be read".into());
        };
        if manifest.tenant != self.tenant
            || manifest.site != site
            || manifest.release != target.release
        {
            return mismatch("the manifest belongs to another release".into());
        }
        for document in manifest.documents.values() {
            let key = keys::blob(self.tenant, &document.sha256);
            let wrong = match bucket.head(&key).await? {
                None => "is missing",
                Some(info) if info.bytes != document.bytes => "has another size",
                Some(info) if info.sha256 != Some(document.sha256) => "has another digest",
                Some(_) => continue,
            };
            return mismatch(format!("the object {key} {wrong}"));
        }
        Ok(Ok(()))
    }

    /// Does the work of a state before activation and moves the publication
    /// on. Answers with a failure when the publication cannot go on.
    async fn prepare(&mut self, publication: &PublicationRecord) -> Checked<()> {
        use PublicationState as S;
        let id = publication.id;
        let now = self.ports.now();

        match publication.state {
            S::Requested => {}
            S::Validating => {
                if let Err(failure) = self.release_of(publication).await? {
                    return Ok(Err(failure));
                }
            }
            S::Building => {
                let built = match self.release_of(publication).await? {
                    Ok(built) => built,
                    Err(failure) => return Ok(Err(failure)),
                };
                // Records the manifest and moves on to uploading, in one
                // statement.
                self.data
                    .set_built(id, &built.manifest_sha256, size_of(&built.manifest), now)
                    .await?;
                return Ok(Ok(()));
            }
            S::Uploading => {
                let built = match self.release_of(publication).await? {
                    Ok(built) => built,
                    Err(failure) => return Ok(Err(failure)),
                };
                if publication.manifest != Some((built.manifest_sha256, size_of(&built.manifest))) {
                    return Ok(Err(Failure::new(
                        FailureCode::NotDeterministic,
                        "building the release again gave another manifest",
                    )));
                }
                // Each object is written only if there is none under its
                // key. Whether what is under a key is the right object is
                // not asked here: the next state confirms every object of
                // the release, and nothing is activated before that.
                let bucket = self.ports.published().open();
                for document in &built.documents {
                    let object = NewObject {
                        body: &document.bytes,
                        sha256: document.sha256,
                        content_type: document.content_type.as_str(),
                    };
                    bucket
                        .create(&keys::blob(self.tenant, &document.sha256), object)
                        .await?;
                }
                let key = keys::manifest(self.tenant, publication.site, publication.release);
                bucket
                    .create(&key, NewObject::json(&built.manifest))
                    .await?;
            }
            S::Verifying => {
                let Some(target) = self.target(publication).await? else {
                    return Ok(Err(Failure::new(
                        FailureCode::ReleaseNotFound,
                        "the site has no such release",
                    )));
                };
                if let Err(failure) = self.verify(publication.site, target).await? {
                    return Ok(Err(failure));
                }
            }
            S::Activating | S::Published | S::Failed => {
                return Err(AppError::Corrupt(format!(
                    "a publication in the state {} was prepared",
                    publication.state
                )));
            }
        }

        if let Some(next) = publication.state.next(publication.kind) {
            // When this changes nothing, somebody else moved the
            // publication. The driver reads it again and goes on from
            // where it is.
            self.data
                .set_state(id, publication.state, next, now)
                .await?;
        }
        Ok(Ok(()))
    }

    /// Replaces the pointer of the site so that it names the target.
    ///
    /// Returns `false` when this driver must stop because the publication
    /// is no longer being activated: somebody else finished it.
    ///
    /// The order inside one attempt is what stops a writer that was
    /// delayed: the pointer is read first, then the publication is
    /// confirmed to be in activation, then the pointer is replaced on the
    /// condition that it is still the version that was read. A writer that
    /// slept through the end of its publication either fails the condition,
    /// or reads a newer pointer and then finds its publication finished.
    /// The pointer carries a generation that only grows, so its bytes — and
    /// with them its version — never repeat.
    async fn activate(
        &self,
        publication: &PublicationRecord,
        target: ActiveRelease,
    ) -> Result<bool, AppError> {
        let bucket = self.ports.published().open();
        let key = keys::pointer(self.tenant, publication.site);
        for _ in 0..ACTIVATION_ATTEMPTS {
            let (pointer, etag) = read_pointer(bucket, self.tenant, publication.site).await?;
            if pointer.active == Some(target) {
                return Ok(true);
            }
            let still_ours = self
                .data
                .publication(publication.id)
                .await?
                .is_some_and(|current| current.state == PublicationState::Activating);
            if !still_ours {
                return Ok(false);
            }
            let next = pointer.advanced(target, self.ports.now()).to_bytes();
            if bucket.replace(&key, &etag, NewObject::json(&next)).await? == Replaced::Stored {
                return Ok(true);
            }
        }
        Err(AppError::Unavailable(
            "the pointer of the site changed while it was being replaced".into(),
        ))
    }

    /// Activates the release of a publication that is being activated, and
    /// ends the publication as published.
    ///
    /// This step has no failure to answer with. Everything that could be
    /// wrong with the release was found before; what can go wrong here is a
    /// store that does not answer, and then the step is repeated.
    async fn finish(&self, publication: &PublicationRecord) -> Result<(), AppError> {
        let now = self.ports.now();
        let target = self.target(publication).await?.ok_or_else(|| {
            AppError::Corrupt("a publication that is being activated has no release".into())
        })?;
        if self.activate(publication, target).await? {
            self.data.complete(publication, now).await?;
        }
        Ok(())
    }

    /// Moves a publication as far as it goes in this request, and returns
    /// it as it is afterwards.
    async fn drive(
        &mut self,
        mut publication: PublicationRecord,
    ) -> Result<PublicationRecord, AppError> {
        // A publication passes fewer states than there are; the bound keeps
        // a defect from turning into an endless loop.
        for _ in 0..PublicationState::ALL.len() {
            if publication.state.is_final() {
                break;
            }
            if publication.state.can_fail() {
                if let Err(failure) = self.prepare(&publication).await? {
                    // The failure was found in the state that this driver
                    // read. If the publication has left that state, the
                    // failure is not recorded, and the driver goes on from
                    // where the publication is.
                    self.data
                        .fail(
                            publication.id,
                            publication.state,
                            failure.code,
                            &failure.detail,
                            self.ports.now(),
                        )
                        .await?;
                }
            } else {
                self.finish(&publication).await?;
            }
            publication = self
                .data
                .publication(publication.id)
                .await?
                .ok_or_else(|| AppError::Corrupt("a publication disappeared".into()))?;
        }
        Ok(publication)
    }

    /// Continues a publication that was made before.
    async fn found(
        &mut self,
        existing: PublicationRecord,
    ) -> Result<RequestedPublication, AppError> {
        Ok(RequestedPublication {
            publication: self.drive(existing).await?,
            made: false,
        })
    }
}

/// Publishes, or serves an earlier release again.
///
/// The key makes the request repeatable: the same key for the same site
/// always means the same publication. Repeating a request whose publication
/// is not finished continues it; repeating one that is finished returns it.
///
/// What a publish contains is frozen here, in the transaction that accepts
/// the request: the revision that is marked ready of every entry, at this
/// moment. Changes after this moment belong to the next publication.
pub async fn request<P: Ports>(
    ports: &P,
    session: &TenantSession,
    site: SiteId,
    request: PublicationRequest,
    key: IdempotencyKey,
) -> Result<RequestedPublication, AppError> {
    session.require(Permission::PublicationRequest)?;
    let site = site_of_session(ports, session, site).await?;
    let mut driver = Driver::new(ports, session);

    if let Some(existing) = driver.data.publication_by_key(site.id, &key).await? {
        if !same_request(&existing, request) {
            return Err(Conflict::IdempotencyKeyReused.into());
        }
        return driver.found(existing).await;
    }

    let now = ports.now();
    // A publish makes a release, whose manifest is known once it is built.
    // A reactivation serves a release that exists, with the manifest it has.
    let (kind, release, manifest) = match request {
        PublicationRequest::Publish => (
            PublicationKind::Publish,
            ReleaseId::from_parts(now, ports.random()),
            None,
        ),
        PublicationRequest::Reactivate(release) => match driver.data.release(release).await? {
            Some(known) if known.site == site.id => (
                PublicationKind::Reactivate,
                release,
                Some((known.manifest_sha256, known.manifest_bytes)),
            ),
            _ => return Err(AppError::invalid("release", "the site has no such release")),
        },
    };
    let new = PublicationRecord {
        id: PublicationId::from_parts(now, ports.random()),
        site: site.id,
        kind,
        state: PublicationState::Requested,
        key: key.clone(),
        release,
        manifest,
        failure: None,
        requested_by: session.principal(),
        requested_at: now,
        updated_at: now,
    };
    // One entry more than a release may have is frozen at most: enough to
    // know that there are too many, without freezing all of them.
    if driver.data.insert_publication(&new, MAX_DOCUMENTS).await? {
        return Ok(RequestedPublication {
            publication: driver.drive(new).await?,
            made: true,
        });
    }
    // Nothing was stored: the same request arrived twice at once, or
    // another publication of the site is not finished.
    match driver.data.publication_by_key(site.id, &key).await? {
        Some(existing) if same_request(&existing, request) => {
            return driver.found(existing).await;
        }
        Some(_) => return Err(Conflict::IdempotencyKeyReused.into()),
        None => {}
    }
    match driver.data.open_publication(site.id).await? {
        Some(open) => Err(Conflict::PublicationInProgress {
            publication: open.id,
        }
        .into()),
        // The other publication finished in this very moment.
        None => Err(AppError::Unavailable(
            "another publication of the site just finished; repeat the request".into(),
        )),
    }
}

/// Gives up a publication that is not finished and has not reached
/// activation. The site serves what it served before.
///
/// A publication that failed already is returned as it is: it is over,
/// which is what the caller wanted. One that is published is not given up,
/// and neither is one that is being activated: its pointer may already be
/// written, and repeating its request finishes it. Both are conflicts.
pub async fn abandon<P: Ports>(
    ports: &P,
    session: &TenantSession,
    id: PublicationId,
) -> Result<PublicationRecord, AppError> {
    session.require(Permission::PublicationRequest)?;
    let data = TenantData::open(ports, session);
    let found = data
        .publication(id)
        .await?
        .ok_or_else(AppError::not_found)?;
    let over = |publication: PublicationRecord| match publication.state {
        PublicationState::Failed => Ok(publication),
        PublicationState::Published => Err(AppError::from(Conflict::AlreadyPublished)),
        _ => Err(AppError::from(Conflict::ActivationStarted)),
    };
    if found.state.is_final() {
        return over(found);
    }
    let detail = format!("given up by {}", session.principal());
    if !data.abandon(id, &detail, ports.now()).await? {
        // Nothing changed: the publication was finished in the meantime, or
        // it has begun to activate.
        return over(
            data.publication(id)
                .await?
                .ok_or_else(AppError::not_found)?,
        );
    }
    data.publication(id).await?.ok_or_else(AppError::not_found)
}

/// A publication of the session's tenant.
pub async fn publication<P: Ports>(
    ports: &P,
    session: &TenantSession,
    id: PublicationId,
) -> Result<PublicationRecord, AppError> {
    session.require(Permission::PublicationRead)?;
    TenantData::open(ports, session)
        .publication(id)
        .await?
        .ok_or_else(AppError::not_found)
}

/// The publications of a site, newest first: those that are published,
/// those that failed, and the one that is not finished, if there is one.
pub async fn publications<P: Ports>(
    ports: &P,
    session: &TenantSession,
    site: SiteId,
) -> Result<Listed<PublicationRecord>, AppError> {
    session.require(Permission::PublicationRead)?;
    let site = site_of_session(ports, session, site).await?;
    TenantData::open(ports, session).publications(site.id).await
}

/// The releases of a site, newest first.
pub async fn releases<P: Ports>(
    ports: &P,
    session: &TenantSession,
    site: SiteId,
) -> Result<Listed<ReleaseRecord>, AppError> {
    session.require(Permission::PublicationRead)?;
    let site = site_of_session(ports, session, site).await?;
    TenantData::open(ports, session).releases(site.id).await
}
