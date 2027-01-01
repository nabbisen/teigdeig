//! Every SQL statement of the system, in one catalogue.
//!
//! The statements are plain SQLite, so the same text runs on D1, on the
//! storage of a Durable Object and on SQLite itself, where the tests run it
//! (decision record 0008).
//!
//! Four rules hold for every statement, and tests check them:
//!
//! 1. A statement belongs to one database, the registry or the tenant data,
//!    and names no table of the other (decision record 0009).
//! 2. A statement on tenant data binds the tenant's identifier as `?1`, for
//!    every table that it reads or writes. The handle that runs these
//!    statements supplies that value itself; a caller cannot choose it.
//! 3. A rule that a caller can run into — a slug that is taken, a revision
//!    that moved, a publication that is in progress — is written into the
//!    statement as a condition, and the caller is told by the number of rows
//!    that changed. The constraints of the schema are the second line, not
//!    the way a caller is answered.
//! 4. A statement that returns rows returns a bounded number of them: it
//!    names one row by its key, or it has a limit that the caller binds.

#[cfg(test)]
mod tests;

/// The database that a statement belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Registry,
    TenantData,
}

/// One statement of the catalogue.
///
/// Only this module makes one, and only the catalogue below does: there is
/// no statement that is not listed there.
#[derive(Debug, PartialEq, Eq)]
pub struct Sql {
    name: &'static str,
    scope: Scope,
    text: &'static str,
}

impl Sql {
    /// The name of the statement in the catalogue.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The database that the statement belongs to.
    #[must_use]
    pub const fn scope(&self) -> Scope {
        self.scope
    }

    /// The SQL, with its parameters as `?1`, `?2`, ….
    #[must_use]
    pub const fn text(&self) -> &'static str {
        self.text
    }
}

macro_rules! catalogue {
    ($($(#[$doc:meta])* $name:ident: $scope:ident = $text:literal;)*) => {
        $(
            $(#[$doc])*
            pub static $name: Sql = Sql { name: stringify!($name), scope: Scope::$scope, text: $text };
        )*

        /// Every statement of the catalogue.
        pub static ALL: &[&Sql] = &[$(&$name),*];
    };
}

catalogue! {
    // ----------------------------------------------------------- registry

    INSERT_PRINCIPAL: Registry =
        "INSERT INTO principals (id, display_name, created_at_ms) VALUES (?1, ?2, ?3)";

    PRINCIPAL: Registry =
        "SELECT id, display_name, created_at_ms FROM principals WHERE id = ?1";

    /// The tenant that has a slug, if one has it.
    TENANT_BY_SLUG: Registry =
        "SELECT id FROM tenants WHERE slug = ?1";

    /// Changes nothing when another tenant has the slug.
    INSERT_TENANT: Registry =
        "INSERT INTO tenants (id, slug, name, state, placement, created_at_ms) \
         SELECT ?1, ?2, ?3, 'active', ?4, ?5 \
         WHERE NOT EXISTS (SELECT 1 FROM tenants WHERE slug = ?2)";

    /// Changes nothing when the tenant does not exist or has the slug.
    INSERT_SITE: Registry =
        "INSERT INTO sites (tenant_id, id, slug, name, created_at_ms) \
         SELECT ?1, ?2, ?3, ?4, ?5 \
         WHERE EXISTS (SELECT 1 FROM tenants WHERE id = ?1) \
           AND NOT EXISTS (SELECT 1 FROM sites WHERE tenant_id = ?1 AND slug = ?3)";

    /// Changes nothing when the tenant does not exist.
    INSERT_OWNER: Registry =
        "INSERT INTO memberships (tenant_id, principal_id, role, created_at_ms) \
         SELECT ?1, ?2, 'owner', ?3 \
         WHERE EXISTS (SELECT 1 FROM tenants WHERE id = ?1)";

    TENANT: Registry =
        "SELECT id, slug, name, state, placement, created_at_ms FROM tenants WHERE id = ?1";

    /// What a session is made of, in one statement. There is a row only
    /// when the tenant exists and the principal is a member of it: a tenant
    /// that does not exist and a tenant that the principal is no member of
    /// are one answer at one cost (decision record 0010).
    SESSION: Registry =
        "SELECT t.state, t.placement, m.role \
         FROM tenants AS t JOIN memberships AS m ON m.tenant_id = t.id \
         WHERE t.id = ?1 AND m.principal_id = ?2";

    SITES: Registry =
        "SELECT id, slug, name, created_at_ms FROM sites \
         WHERE tenant_id = ?1 ORDER BY id LIMIT ?2";

    SITE: Registry =
        "SELECT id, slug, name, created_at_ms FROM sites WHERE tenant_id = ?1 AND id = ?2";

    MEMBERS: Registry =
        "SELECT principal_id, role FROM memberships \
         WHERE tenant_id = ?1 ORDER BY principal_id LIMIT ?2";

    TENANTS_OF_PRINCIPAL: Registry =
        "SELECT m.tenant_id, m.role, t.slug, t.name, t.state \
         FROM memberships AS m JOIN tenants AS t ON t.id = m.tenant_id \
         WHERE m.principal_id = ?1 ORDER BY m.tenant_id LIMIT ?2";

    /// Adds a member or changes a role. Changes nothing when it would take
    /// the role of owner from the only owner.
    SET_MEMBER: Registry =
        "INSERT INTO memberships (tenant_id, principal_id, role, created_at_ms) \
         VALUES (?1, ?2, ?3, ?4) \
         ON CONFLICT (tenant_id, principal_id) DO UPDATE SET role = excluded.role \
         WHERE excluded.role = 'owner' \
            OR memberships.role <> 'owner' \
            OR EXISTS (SELECT 1 FROM memberships AS others \
                WHERE others.tenant_id = ?1 AND others.role = 'owner' AND others.principal_id <> ?2)";

    HOSTNAME: Registry =
        "SELECT hostname, tenant_id, site_id FROM hostnames WHERE hostname = ?1";

    /// Changes nothing when the hostname is bound or the site does not
    /// exist.
    INSERT_HOSTNAME: Registry =
        "INSERT INTO hostnames (hostname, tenant_id, site_id, created_at_ms) \
         SELECT ?1, ?2, ?3, ?4 \
         WHERE NOT EXISTS (SELECT 1 FROM hostnames WHERE hostname = ?1) \
           AND EXISTS (SELECT 1 FROM sites WHERE tenant_id = ?2 AND id = ?3)";

    HOSTNAMES_OF_SITE: Registry =
        "SELECT hostname FROM hostnames \
         WHERE tenant_id = ?1 AND site_id = ?2 ORDER BY hostname LIMIT ?3";

    // -------------------------------------------------------- tenant data

    /// Changes nothing when an entry of the schema has the slug.
    INSERT_ENTRY: TenantData =
        "INSERT INTO entries \
         (tenant_id, id, schema, slug, head_revision, ready_revision, created_at_ms, updated_at_ms) \
         SELECT ?1, ?2, ?3, ?4, 1, NULL, ?5, ?5 \
         WHERE NOT EXISTS \
           (SELECT 1 FROM entries WHERE tenant_id = ?1 AND schema = ?3 AND slug = ?4)";

    /// Changes nothing when the entry was not inserted.
    INSERT_FIRST_REVISION: TenantData =
        "INSERT INTO revisions \
         (tenant_id, entry_id, number, schema_version, fields, author_id, created_at_ms) \
         SELECT ?1, ?2, 1, ?3, ?4, ?5, ?6 \
         WHERE EXISTS (SELECT 1 FROM entries WHERE tenant_id = ?1 AND id = ?2)";

    ENTRY: TenantData =
        "SELECT id, schema, slug, head_revision, ready_revision, created_at_ms, updated_at_ms \
         FROM entries WHERE tenant_id = ?1 AND id = ?2";

    /// The newest entries first.
    ENTRIES: TenantData =
        "SELECT id, schema, slug, head_revision, ready_revision, created_at_ms, updated_at_ms \
         FROM entries WHERE tenant_id = ?1 ORDER BY id DESC LIMIT ?2";

    REVISION: TenantData =
        "SELECT number, schema_version, fields, author_id, created_at_ms \
         FROM revisions WHERE tenant_id = ?1 AND entry_id = ?2 AND number = ?3";

    /// Changes nothing when the newest revision is not `?3`.
    APPEND_REVISION: TenantData =
        "INSERT INTO revisions \
         (tenant_id, entry_id, number, schema_version, fields, author_id, created_at_ms) \
         SELECT ?1, ?2, ?3 + 1, ?4, ?5, ?6, ?7 \
         FROM entries WHERE tenant_id = ?1 AND id = ?2 AND head_revision = ?3";

    /// Changes nothing when the newest revision is not `?3`.
    ADVANCE_HEAD: TenantData =
        "UPDATE entries SET head_revision = ?3 + 1, updated_at_ms = ?4 \
         WHERE tenant_id = ?1 AND id = ?2 AND head_revision = ?3";

    /// Changes nothing when the entry has no revision `?3`.
    MARK_READY: TenantData =
        "UPDATE entries SET ready_revision = ?3, updated_at_ms = ?4 \
         WHERE tenant_id = ?1 AND id = ?2 AND head_revision >= ?3 AND ?3 >= 1";

    WITHDRAW: TenantData =
        "UPDATE entries SET ready_revision = NULL, updated_at_ms = ?3 \
         WHERE tenant_id = ?1 AND id = ?2";

    PUBLICATION: TenantData =
        "SELECT id, site_id, kind, state, idempotency_key, release_id, manifest_sha256, \
                manifest_bytes, failure_code, failure_detail, requested_by, requested_at_ms, \
                updated_at_ms \
         FROM publications WHERE tenant_id = ?1 AND id = ?2";

    PUBLICATION_BY_KEY: TenantData =
        "SELECT id, site_id, kind, state, idempotency_key, release_id, manifest_sha256, \
                manifest_bytes, failure_code, failure_detail, requested_by, requested_at_ms, \
                updated_at_ms \
         FROM publications WHERE tenant_id = ?1 AND site_id = ?2 AND idempotency_key = ?3";

    /// The publication of a site that is not finished, if there is one.
    OPEN_PUBLICATION: TenantData =
        "SELECT id, site_id, kind, state, idempotency_key, release_id, manifest_sha256, \
                manifest_bytes, failure_code, failure_detail, requested_by, requested_at_ms, \
                updated_at_ms \
         FROM publications \
         WHERE tenant_id = ?1 AND site_id = ?2 AND state NOT IN ('published', 'failed')";

    PUBLICATIONS: TenantData =
        "SELECT id, site_id, kind, state, idempotency_key, release_id, manifest_sha256, \
                manifest_bytes, failure_code, failure_detail, requested_by, requested_at_ms, \
                updated_at_ms \
         FROM publications WHERE tenant_id = ?1 AND site_id = ?2 ORDER BY id DESC LIMIT ?3";

    /// Changes nothing when the site has a publication that is not
    /// finished, or one with the same idempotency key. The manifest is
    /// known at this moment only when an earlier release is served again.
    ///
    /// The two are asked apart, so that each is answered from an index: the
    /// first in the words of the condition of its index.
    INSERT_PUBLICATION: TenantData =
        "INSERT INTO publications \
         (tenant_id, id, site_id, kind, state, idempotency_key, release_id, requested_by, \
          requested_at_ms, updated_at_ms, manifest_sha256, manifest_bytes) \
         SELECT ?1, ?2, ?3, ?4, 'requested', ?5, ?6, ?7, ?8, ?8, ?9, ?10 \
         WHERE NOT EXISTS \
           (SELECT 1 FROM publications \
            WHERE tenant_id = ?1 AND site_id = ?3 AND state NOT IN ('published', 'failed')) \
           AND NOT EXISTS \
           (SELECT 1 FROM publications \
            WHERE tenant_id = ?1 AND site_id = ?3 AND idempotency_key = ?5)";

    /// Freezes what a publication publishes: the revision of every entry
    /// that is marked ready, at this moment. Changes nothing when the
    /// publication was not inserted just before.
    ///
    /// At most `?3` entries are frozen. The caller binds one more than a
    /// release may have: a publication that froze that many has too many,
    /// and is known to have without anything being counted or read.
    FREEZE_INPUTS: TenantData =
        "INSERT INTO publication_inputs \
         (tenant_id, publication_id, entry_id, revision, schema, slug) \
         SELECT ?1, ?2, id, ready_revision, schema, slug \
         FROM entries \
         WHERE tenant_id = ?1 AND ready_revision IS NOT NULL \
           AND EXISTS \
             (SELECT 1 FROM publications \
              WHERE tenant_id = ?1 AND id = ?2 AND kind = 'publish' AND state = 'requested') \
         ORDER BY id LIMIT ?3";

    /// How much a publication froze: the number of its inputs, and the
    /// bytes of their fields together. A publication is measured with this
    /// before any of its inputs is read.
    INPUT_TOTALS: TenantData =
        "SELECT COUNT(*) AS inputs, COALESCE(SUM(LENGTH(CAST(r.fields AS BLOB))), 0) AS bytes \
         FROM publication_inputs AS i \
         JOIN revisions AS r ON r.entry_id = i.entry_id AND r.number = i.revision \
         WHERE i.tenant_id = ?1 AND r.tenant_id = ?1 AND i.publication_id = ?2";

    INPUTS: TenantData =
        "SELECT i.schema, i.slug, r.schema_version, r.fields \
         FROM publication_inputs AS i \
         JOIN revisions AS r ON r.entry_id = i.entry_id AND r.number = i.revision \
         WHERE i.tenant_id = ?1 AND r.tenant_id = ?1 AND i.publication_id = ?2 \
         ORDER BY i.schema, i.slug LIMIT ?3";

    /// Moves a publication from the state `?3` to the state `?4`. Changes
    /// nothing when the publication is not in the state `?3`: somebody else
    /// moved it.
    SET_STATE: TenantData =
        "UPDATE publications SET state = ?4, updated_at_ms = ?5 \
         WHERE tenant_id = ?1 AND id = ?2 AND state = ?3";

    /// Records the manifest that was built and moves on to uploading.
    SET_BUILT: TenantData =
        "UPDATE publications \
         SET state = 'uploading', manifest_sha256 = ?3, manifest_bytes = ?4, updated_at_ms = ?5 \
         WHERE tenant_id = ?1 AND id = ?2 AND state = 'building'";

    /// Ends a publication as failed, if it is still in the state `?3` in
    /// which the failure was found, and that state is before activation.
    /// Changes nothing otherwise: somebody else moved the publication, and
    /// what was found about an earlier state says nothing about it now.
    ///
    /// From activation on a publication never fails: the pointer of its
    /// site may already name its release.
    FAIL: TenantData =
        "UPDATE publications \
         SET state = 'failed', failure_code = ?4, failure_detail = ?5, updated_at_ms = ?6 \
         WHERE tenant_id = ?1 AND id = ?2 AND state = ?3 \
           AND state IN ('requested', 'validating', 'building', 'uploading', 'verifying')";

    /// Gives up a publication that has not reached activation. Changes
    /// nothing from activation on: the pointer may already be written, and
    /// then the publication can only be finished.
    ABANDON: TenantData =
        "UPDATE publications \
         SET state = 'failed', failure_code = 'abandoned', failure_detail = ?3, updated_at_ms = ?4 \
         WHERE tenant_id = ?1 AND id = ?2 \
           AND state IN ('requested', 'validating', 'building', 'uploading', 'verifying')";

    /// Records the release of a publication that is being activated. A
    /// release has one document for each of its inputs, and the index.
    INSERT_RELEASE: TenantData =
        "INSERT INTO releases \
         (tenant_id, id, site_id, publication_id, manifest_sha256, manifest_bytes, documents, \
          created_at_ms) \
         SELECT ?1, release_id, site_id, id, manifest_sha256, manifest_bytes, \
                1 + (SELECT COUNT(*) FROM publication_inputs \
                     WHERE tenant_id = ?1 AND publication_id = ?2), \
                ?3 \
         FROM publications \
         WHERE tenant_id = ?1 AND id = ?2 AND state = 'activating' AND kind = 'publish'";

    SET_PUBLISHED: TenantData =
        "UPDATE publications SET state = 'published', updated_at_ms = ?3 \
         WHERE tenant_id = ?1 AND id = ?2 AND state = 'activating'";

    RELEASE: TenantData =
        "SELECT id, site_id, publication_id, manifest_sha256, manifest_bytes, documents, \
                created_at_ms \
         FROM releases WHERE tenant_id = ?1 AND id = ?2";

    RELEASES: TenantData =
        "SELECT id, site_id, publication_id, manifest_sha256, manifest_bytes, documents, \
                created_at_ms \
         FROM releases WHERE tenant_id = ?1 AND site_id = ?2 ORDER BY id DESC LIMIT ?3";
}
