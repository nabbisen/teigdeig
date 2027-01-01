-- Indexes that keep the work of a statement from growing with what is stored.
-- Indexes only: no table and no row changes, and no statement answers
-- otherwise for them.

-- The publications of one site, in the order in which they are listed.
CREATE INDEX publications_by_site ON publications (tenant_id, site_id, id);

-- The entries that are marked ready and no other, in the order in which a
-- publication freezes them.
CREATE INDEX entries_ready ON entries (tenant_id, id) WHERE ready_revision IS NOT NULL;
