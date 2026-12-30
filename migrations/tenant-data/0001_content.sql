-- The data of tenants: what they made (decision records 0008 and 0009).
--
-- The schema is the same for every placement of a tenant's data. Every row
-- carries the identifier of its tenant, and every primary key and every
-- foreign key includes it, so a row of one tenant cannot reference a row of
-- another, whether the tenants share a database or not.

CREATE TABLE entries (
    tenant_id TEXT NOT NULL,
    id TEXT NOT NULL,
    schema TEXT NOT NULL,
    slug TEXT NOT NULL,
    -- The number of the newest revision.
    head_revision INTEGER NOT NULL CHECK (head_revision >= 1),
    -- The revision that the next release contains, if any.
    ready_revision INTEGER
        CHECK (ready_revision IS NULL OR (ready_revision >= 1 AND ready_revision <= head_revision)),
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, id),
    UNIQUE (tenant_id, schema, slug)
) STRICT;

-- A revision never changes after it was written.
CREATE TABLE revisions (
    tenant_id TEXT NOT NULL,
    entry_id TEXT NOT NULL,
    number INTEGER NOT NULL CHECK (number >= 1),
    schema_version INTEGER NOT NULL CHECK (schema_version >= 1),
    fields TEXT NOT NULL,
    author_id TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, entry_id, number),
    FOREIGN KEY (tenant_id, entry_id) REFERENCES entries (tenant_id, id)
) STRICT;

CREATE TABLE publications (
    tenant_id TEXT NOT NULL,
    id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('publish', 'reactivate')),
    state TEXT NOT NULL CHECK (
        state IN (
            'requested', 'validating', 'building', 'uploading',
            'verifying', 'activating', 'published', 'failed'
        )
    ),
    idempotency_key TEXT NOT NULL,
    -- The release that the publication makes, or serves again.
    release_id TEXT NOT NULL,
    manifest_sha256 TEXT,
    manifest_bytes INTEGER,
    failure_code TEXT,
    failure_detail TEXT,
    requested_by TEXT NOT NULL,
    requested_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, id),
    UNIQUE (tenant_id, site_id, idempotency_key)
) STRICT;

-- One publication at a time for a site (decision record 0006). The
-- statement that inserts a publication checks this itself; the index is the
-- second line.
CREATE UNIQUE INDEX publications_one_open_per_site
ON publications (tenant_id, site_id)
WHERE state NOT IN ('published', 'failed');

-- What a publication publishes, frozen when it was requested: which
-- revision of which entry, under which schema and slug.
CREATE TABLE publication_inputs (
    tenant_id TEXT NOT NULL,
    publication_id TEXT NOT NULL,
    entry_id TEXT NOT NULL,
    revision INTEGER NOT NULL,
    schema TEXT NOT NULL,
    slug TEXT NOT NULL,
    PRIMARY KEY (tenant_id, publication_id, entry_id),
    FOREIGN KEY (tenant_id, publication_id) REFERENCES publications (tenant_id, id),
    FOREIGN KEY (tenant_id, entry_id, revision) REFERENCES revisions (tenant_id, entry_id, number)
) STRICT;

-- A release exists here once its publication is published.
CREATE TABLE releases (
    tenant_id TEXT NOT NULL,
    id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    publication_id TEXT NOT NULL,
    manifest_sha256 TEXT NOT NULL,
    manifest_bytes INTEGER NOT NULL,
    documents INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, id),
    FOREIGN KEY (tenant_id, publication_id) REFERENCES publications (tenant_id, id)
) STRICT;

CREATE INDEX releases_by_site ON releases (tenant_id, site_id, id);
