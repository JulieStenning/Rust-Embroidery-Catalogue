ALTER TABLE designs ADD COLUMN is_archived INTEGER NOT NULL DEFAULT 0;

CREATE INDEX IF NOT EXISTS ix_designs_is_archived ON designs (
    is_archived,
    filename COLLATE NOCASE ASC,
    id ASC
);
