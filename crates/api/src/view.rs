//! What a client gets.
//!
//! Every answer is written out here, member by member: a stored record is
//! never serialized as it is, so a column that is added to a table does not
//! appear in an answer by accident. Times are text in RFC 3339, in UTC.
//!
//! A list never passes for more than it is. Beside every list `name` that
//! can grow with what is stored there is a member `name_complete`: `false`
//! says that there is more than the list holds.

use serde_json::{Map, Value, json};
use teigdeig_app::authoring::EntryDetail;
use teigdeig_app::control::{CreatedTenant, SiteStatus, TenantOverview};
use teigdeig_app::error::AppError;
use teigdeig_app::list::Listed;
use teigdeig_app::registry::{
    HostRecord, PrincipalRecord, SiteRecord, TenantMembership, TenantRecord,
};
use teigdeig_app::tenant_data::{EntryRecord, PublicationRecord, ReleaseRecord};
use teigdeig_core::authz::Membership;
use teigdeig_core::content::{FieldDef, FieldKind, STARTER_PACK};

use crate::sign_in::Caller;

fn list<T>(items: &[T], view: impl Fn(&T) -> Value) -> Value {
    Value::Array(items.iter().map(view).collect())
}

/// Writes a list that can grow with what is stored, and beside it whether
/// it is complete.
fn put<T>(
    members: &mut Map<String, Value>,
    name: &str,
    listed: &Listed<T>,
    view: impl Fn(&T) -> Value,
) {
    members.insert(name.to_owned(), list(&listed.items, view));
    members.insert(format!("{name}_complete"), Value::Bool(listed.complete));
}

/// An answer that is one such list.
fn listing<T>(name: &str, listed: &Listed<T>, view: impl Fn(&T) -> Value) -> Value {
    let mut members = Map::new();
    put(&mut members, name, listed, view);
    Value::Object(members)
}

pub(crate) fn me<P: ?Sized>(caller: &Caller<'_, P>, tenants: &Listed<TenantMembership>) -> Value {
    let mut members = Map::new();
    members.insert("principal".to_owned(), json!(caller.principal()));
    members.insert("operator".to_owned(), json!(caller.operator().is_some()));
    put(&mut members, "tenants", tenants, |tenant| {
        json!({
            "id": tenant.tenant,
            "slug": tenant.slug,
            "name": tenant.name,
            "state": tenant.state.name(),
            "role": tenant.role.name(),
        })
    });
    Value::Object(members)
}

fn field(definition: &FieldDef) -> Value {
    let mut members = Map::new();
    members.insert("name".to_owned(), json!(definition.name));
    members.insert("kind".to_owned(), json!(definition.kind.name()));
    members.insert("required".to_owned(), json!(definition.required));
    match definition.kind {
        FieldKind::Text {
            max_chars,
            multiline,
        } => {
            members.insert("max_chars".to_owned(), json!(max_chars));
            members.insert("multiline".to_owned(), json!(multiline));
        }
        FieldKind::Integer { min, max } => {
            members.insert("min".to_owned(), json!(min));
            members.insert("max".to_owned(), json!(max));
        }
        FieldKind::Boolean => {}
    }
    Value::Object(members)
}

pub(crate) fn schemas() -> Value {
    json!({
        "schemas": list(STARTER_PACK, |schema| json!({
            "id": schema.id,
            "version": schema.version,
            "fields": list(schema.fields, field),
        })),
    })
}

pub(crate) fn principal(record: &PrincipalRecord) -> Value {
    json!({
        "id": record.id,
        "display_name": record.display_name,
        "created_at": record.created_at.to_string(),
    })
}

fn tenant(record: &TenantRecord) -> Value {
    json!({
        "id": record.id,
        "slug": record.slug,
        "name": record.name,
        "state": record.state.name(),
        "created_at": record.created_at.to_string(),
    })
}

fn site(record: &SiteRecord) -> Map<String, Value> {
    let mut members = Map::new();
    members.insert("id".to_owned(), json!(record.id));
    members.insert("slug".to_owned(), json!(record.slug));
    members.insert("name".to_owned(), json!(record.name));
    members.insert(
        "created_at".to_owned(),
        json!(record.created_at.to_string()),
    );
    members
}

pub(crate) fn created_tenant(created: &CreatedTenant) -> Value {
    json!({ "tenant": tenant(&created.tenant), "site": site(&created.site) })
}

fn site_status(status: &SiteStatus) -> Value {
    let mut members = site(&status.site);
    put(&mut members, "hostnames", &status.hostnames, |hostname| {
        json!(hostname)
    });
    members.insert("generation".to_owned(), json!(status.generation));
    members.insert("active_release".to_owned(), json!(status.active_release));
    Value::Object(members)
}

/// The permissions are those that the caller can use now: a tenant that is
/// suspended takes those away that change something.
pub(crate) fn overview(overview: &TenantOverview) -> Value {
    let mut members = Map::new();
    members.insert("tenant".to_owned(), tenant(&overview.tenant));
    members.insert("role".to_owned(), json!(overview.role.name()));
    members.insert(
        "permissions".to_owned(),
        list(&overview.permissions, |permission| json!(permission.name())),
    );
    put(&mut members, "sites", &overview.sites, site_status);
    Value::Object(members)
}

pub(crate) fn binding(record: &HostRecord) -> Value {
    json!({ "hostname": record.hostname, "tenant": record.tenant, "site": record.site })
}

pub(crate) fn membership(member: &Membership) -> Value {
    json!({ "principal": member.principal, "role": member.role.name() })
}

pub(crate) fn members(all: &Listed<Membership>) -> Value {
    listing("members", all, membership)
}

pub(crate) fn entry(record: &EntryRecord) -> Value {
    json!({
        "id": record.id,
        "schema": record.schema,
        "slug": record.slug,
        "head_revision": record.head_revision,
        "ready_revision": record.ready_revision,
        "created_at": record.created_at.to_string(),
        "updated_at": record.updated_at.to_string(),
    })
}

pub(crate) fn entries(all: &Listed<EntryRecord>) -> Value {
    listing("entries", all, entry)
}

/// An entry with one of its revisions. The fields are stored as JSON text
/// and go out as JSON.
pub(crate) fn entry_detail(detail: &EntryDetail) -> Result<Value, AppError> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(&detail.revision.fields) else {
        return Err(AppError::Corrupt(
            "the stored fields of a revision cannot be read".into(),
        ));
    };
    Ok(json!({
        "entry": entry(&detail.entry),
        "revision": {
            "number": detail.revision.number,
            "schema_version": detail.revision.schema_version,
            "fields": fields,
            "author": detail.revision.author,
            "created_at": detail.revision.created_at.to_string(),
        },
    }))
}

fn manifest(sha256: &impl ToString, bytes: u64) -> Value {
    json!({ "sha256": sha256.to_string(), "bytes": bytes })
}

pub(crate) fn publication(record: &PublicationRecord) -> Value {
    json!({
        "id": record.id,
        "site": record.site,
        "kind": record.kind.name(),
        "state": record.state.name(),
        "finished": record.state.is_final(),
        "idempotency_key": record.key,
        "release": record.release,
        "manifest": record.manifest.as_ref().map(|(sha256, bytes)| manifest(sha256, *bytes)),
        "failure": record.failure.as_ref().map(|(code, detail)| json!({
            "code": code.name(),
            "detail": detail,
        })),
        "requested_by": record.requested_by,
        "requested_at": record.requested_at.to_string(),
        "updated_at": record.updated_at.to_string(),
    })
}

pub(crate) fn publications(all: &Listed<PublicationRecord>) -> Value {
    listing("publications", all, publication)
}

pub(crate) fn releases(all: &Listed<ReleaseRecord>) -> Value {
    listing("releases", all, |record| {
        json!({
            "id": record.id,
            "site": record.site,
            "publication": record.publication,
            "documents": record.documents,
            "manifest": manifest(&record.manifest_sha256, record.manifest_bytes),
            "created_at": record.created_at.to_string(),
        })
    })
}
