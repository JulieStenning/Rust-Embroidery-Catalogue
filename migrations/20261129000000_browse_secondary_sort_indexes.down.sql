DROP INDEX IF EXISTS ix_designs_filename;
DROP INDEX IF EXISTS ix_designs_filename_desc;
DROP INDEX IF EXISTS ix_designs_date_added_asc;
DROP INDEX IF EXISTS ix_designs_date_added_desc;
DROP INDEX IF EXISTS ix_designs_date_updated_asc;
DROP INDEX IF EXISTS ix_designs_date_updated_desc;
DROP INDEX IF EXISTS ix_designs_rating_asc;
DROP INDEX IF EXISTS ix_designs_rating_desc;
DROP INDEX IF EXISTS ix_designs_stitched_asc;
DROP INDEX IF EXISTS ix_designs_stitched_desc;

CREATE INDEX IF NOT EXISTS ix_designs_filename ON designs (
    filename COLLATE NOCASE ASC,
    id ASC,
    image_tags_verified,
    stitching_tags_verified,
    filepath
);

CREATE INDEX IF NOT EXISTS ix_designs_date_added_asc ON designs (
    COALESCE(date_added, '') ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_date_added_desc ON designs (
    COALESCE(date_added, '') DESC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_date_updated_asc ON designs (
    COALESCE(date_updated, date_added, '') ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_date_updated_desc ON designs (
    COALESCE(date_updated, date_added, '') DESC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_rating_asc ON designs (
    COALESCE(rating, -1) ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_rating_desc ON designs (
    COALESCE(rating, -1) DESC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_stitched_asc ON designs (
    is_stitched ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_stitched_desc ON designs (
    is_stitched DESC,
    filename COLLATE NOCASE ASC,
    id ASC
);

ANALYZE designs;
