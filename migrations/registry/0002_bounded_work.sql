-- Indexes that keep the work of a statement from growing with what is stored.
-- Indexes only: no table and no row changes, and no statement answers
-- otherwise for them.

-- The hostnames of one site, in the order in which they are listed.
CREATE INDEX hostnames_by_site_and_name ON hostnames (tenant_id, site_id, hostname);

-- The owners of a tenant and no other member: "is there another owner" is
-- answered without looking at the rest.
CREATE INDEX memberships_owners ON memberships (tenant_id, principal_id) WHERE role = 'owner';
