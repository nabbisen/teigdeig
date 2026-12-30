-- The registry: who is who, and whose is what (decision record 0009).
--
-- This database holds no content. The data of tenants is another database,
-- and no statement names tables of both.

CREATE TABLE principals (
    id TEXT NOT NULL PRIMARY KEY,
    display_name TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE tenants (
    id TEXT NOT NULL PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('active', 'suspended')),
    -- Where the data of the tenant lives (decision record 0008).
    placement TEXT NOT NULL CHECK (placement IN ('shared')),
    created_at_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE sites (
    tenant_id TEXT NOT NULL REFERENCES tenants (id),
    id TEXT NOT NULL,
    slug TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, id),
    UNIQUE (tenant_id, slug)
) STRICT;

CREATE TABLE memberships (
    tenant_id TEXT NOT NULL REFERENCES tenants (id),
    principal_id TEXT NOT NULL REFERENCES principals (id),
    role TEXT NOT NULL CHECK (role IN ('owner', 'editor', 'publisher', 'viewer')),
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, principal_id)
) STRICT;

-- "Which tenants is this principal a member of" is asked for every request
-- that lists them; the primary key answers the other question.
CREATE INDEX memberships_by_principal ON memberships (principal_id, tenant_id);

-- A hostname belongs to at most one site (decision record 0012). The key is
-- the canonical spelling of the hostname.
CREATE TABLE hostnames (
    hostname TEXT NOT NULL PRIMARY KEY,
    tenant_id TEXT NOT NULL,
    site_id TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    FOREIGN KEY (tenant_id, site_id) REFERENCES sites (tenant_id, id)
) STRICT;

CREATE INDEX hostnames_by_site ON hostnames (tenant_id, site_id);
