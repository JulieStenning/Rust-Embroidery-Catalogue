DROP INDEX IF EXISTS ix_designs_is_archived;

ALTER TABLE designs DROP COLUMN is_archived;
