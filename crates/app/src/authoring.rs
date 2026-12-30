//! Use cases of the authoring plane: entries and their revisions.
//!
//! A revision never changes. Saving writes a new one after the newest, and
//! only if the newest is still the one that the author started from: two
//! people who edit the same entry cannot silently overwrite each other.
//! Nothing here is public. An entry reaches the public only through a
//! publication, and only in the revision that was marked ready.

use serde_json::{Map, Value};
use teigdeig_core::authz::Permission;
use teigdeig_core::content::{self, FieldProblems, MAX_FIELDS_BYTES, Schema};
use teigdeig_core::id::EntryId;
use teigdeig_core::slug::Slug;

use crate::error::{AppError, Conflict, Problems};
use crate::list::Listed;
use crate::ports::Ports;
use crate::tenant_data::{EntryRecord, NewRevision, RevisionRecord, TenantData, TenantSession};

/// What an author gives to create an entry.
#[derive(Debug, Clone, PartialEq)]
pub struct NewEntry {
    /// The identifier of a schema of the starter pack, such as `article`.
    pub schema: String,
    pub slug: Slug,
    pub fields: Map<String, Value>,
}

/// An entry with one of its revisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryDetail {
    pub entry: EntryRecord,
    pub revision: RevisionRecord,
}

fn problems(found: FieldProblems) -> AppError {
    AppError::Invalid(
        found
            .into_iter()
            .map(|(field, problem)| (format!("fields.{field}"), problem.to_string()))
            .collect::<Problems>(),
    )
}

/// Validates fields against a schema and returns them as they are stored.
fn stored_fields(schema: &Schema, fields: &Map<String, Value>) -> Result<String, AppError> {
    let json = schema.validate(fields).map_err(problems)?.to_json();
    // The limits of every schema fit into this one, and a test of the
    // schemas holds them to it: an input that is valid is never too large.
    // The check stays, as the second line.
    if json.len() > MAX_FIELDS_BYTES {
        return Err(AppError::invalid(
            "fields",
            format!("the fields are larger than {MAX_FIELDS_BYTES} bytes"),
        ));
    }
    Ok(json)
}

async fn detail<P: Ports>(
    data: &TenantData<'_, P::Sql>,
    entry: EntryRecord,
    number: u32,
) -> Result<EntryDetail, AppError> {
    let revision = data
        .revision(entry.id, number)
        .await?
        .ok_or_else(|| AppError::Corrupt("an entry has no row for one of its revisions".into()))?;
    Ok(EntryDetail { entry, revision })
}

/// Creates an entry with its first revision.
pub async fn create_entry<P: Ports>(
    ports: &P,
    session: &TenantSession,
    new: NewEntry,
) -> Result<EntryDetail, AppError> {
    session.require(Permission::ContentWrite)?;
    let schema = content::latest(&new.schema)
        .ok_or_else(|| AppError::invalid("schema", "there is no such schema"))?;
    let schema_slug = Slug::parse(schema.id)
        .map_err(|error| AppError::Corrupt(format!("the identifier of a schema: {error}")))?;
    let fields = stored_fields(schema, &new.fields)?;

    let now = ports.now();
    let id = EntryId::from_parts(now, ports.random());
    let data = TenantData::open(ports, session);
    let first = NewRevision {
        schema_version: schema.version,
        fields: &fields,
        author: session.principal(),
        at: now,
    };
    if !data
        .insert_entry(id, &schema_slug, &new.slug, first)
        .await?
    {
        return Err(Conflict::EntrySlugTaken.into());
    }
    let entry = data
        .entry(id)
        .await?
        .ok_or_else(|| AppError::Corrupt("an entry that was just stored is not there".into()))?;
    detail::<P>(&data, entry, 1).await
}

/// Saves a new revision of an entry, after the revision `based_on`, and
/// returns the entry with the revision that was saved.
///
/// Refused with a conflict when the entry has a newer revision than
/// `based_on`: somebody else saved in the meantime. A `based_on` that the
/// entry never had is not a conflict but an invalid value. The revision
/// that is marked ready does not change: saving never changes what the next
/// release contains.
pub async fn save_revision<P: Ports>(
    ports: &P,
    session: &TenantSession,
    id: EntryId,
    based_on: u32,
    fields: &Map<String, Value>,
) -> Result<EntryDetail, AppError> {
    session.require(Permission::ContentWrite)?;
    let data = TenantData::open(ports, session);
    let entry = data.entry(id).await?.ok_or_else(AppError::not_found)?;
    // A new revision follows the newest version of the schema.
    let schema = content::latest(entry.schema.as_str())
        .ok_or_else(|| AppError::Corrupt("an entry follows a schema that does not exist".into()))?;

    // Everything that is wrong with the input is said at once.
    let mut wrong = Problems::new();
    if based_on < 1 || based_on > entry.head_revision {
        wrong.insert(
            "based_on".to_owned(),
            "the entry has no such revision".to_owned(),
        );
    }
    let fields = match stored_fields(schema, fields) {
        Ok(fields) => Some(fields),
        Err(AppError::Invalid(found)) => {
            wrong.extend(found);
            None
        }
        Err(other) => return Err(other),
    };
    let Some(fields) = fields.filter(|_| wrong.is_empty()) else {
        return Err(AppError::Invalid(wrong));
    };
    if based_on < entry.head_revision {
        return Err(Conflict::RevisionMoved {
            head: entry.head_revision,
        }
        .into());
    }

    let revision = NewRevision {
        schema_version: schema.version,
        fields: &fields,
        author: session.principal(),
        at: ports.now(),
    };
    if !data.append_revision(id, based_on, revision).await? {
        // Somebody else saved between the reading and the writing.
        let head = data
            .entry(id)
            .await?
            .map_or(entry.head_revision, |now| now.head_revision);
        return Err(Conflict::RevisionMoved { head }.into());
    }
    // The revision that this call saved is the one after `based_on`. The
    // entry may have moved on since: its newest revision is whatever it is
    // now, and the answer does not pass that off as the caller's own.
    let saved = based_on.saturating_add(1);
    let entry = data.entry(id).await?.ok_or_else(AppError::not_found)?;
    detail::<P>(&data, entry, saved).await
}

/// Marks a revision of an entry as the one that the next release contains,
/// or with `None` withdraws the entry from the next release.
///
/// This changes nothing that the public sees. It decides what the next
/// publication freezes.
pub async fn mark_ready<P: Ports>(
    ports: &P,
    session: &TenantSession,
    id: EntryId,
    revision: Option<u32>,
) -> Result<EntryRecord, AppError> {
    session.require(Permission::ContentMarkReady)?;
    let data = TenantData::open(ports, session);
    let entry = data.entry(id).await?.ok_or_else(AppError::not_found)?;
    if let Some(number) = revision
        && (number < 1 || number > entry.head_revision)
    {
        return Err(AppError::invalid(
            "revision",
            "the entry has no such revision",
        ));
    }
    if !data.mark_ready(id, revision, ports.now()).await? {
        return Err(AppError::invalid(
            "revision",
            "the entry has no such revision",
        ));
    }
    data.entry(id).await?.ok_or_else(AppError::not_found)
}

/// An entry with its newest revision, or with the revision `number`.
pub async fn entry<P: Ports>(
    ports: &P,
    session: &TenantSession,
    id: EntryId,
    number: Option<u32>,
) -> Result<EntryDetail, AppError> {
    session.require(Permission::ContentRead)?;
    let data = TenantData::open(ports, session);
    let entry = data.entry(id).await?.ok_or_else(AppError::not_found)?;
    let number = number.unwrap_or(entry.head_revision);
    let revision = data
        .revision(id, number)
        .await?
        .ok_or_else(AppError::not_found)?;
    Ok(EntryDetail { entry, revision })
}

/// The entries of the session's tenant, newest first.
pub async fn entries<P: Ports>(
    ports: &P,
    session: &TenantSession,
) -> Result<Listed<EntryRecord>, AppError> {
    session.require(Permission::ContentRead)?;
    TenantData::open(ports, session).entries().await
}
