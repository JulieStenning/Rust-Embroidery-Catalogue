-- Rebuild browse sort indexes to match updated hardcoded secondary/tertiary tiebreakers:
-- - Name: filename -> folder ASC -> id ASC (with ASC and DESC covering indexes)
-- - Date Added: date_added -> folder ASC -> filename ASC -> id ASC
-- - Date Updated: date_updated -> folder ASC -> filename ASC -> id ASC
-- - Rating: rating -> filename ASC -> folder ASC -> id ASC
-- - Stitched: is_stitched -> folder ASC -> filename ASC -> id ASC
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
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    id ASC,
    image_tags_verified,
    stitching_tags_verified,
    filepath
);

CREATE INDEX IF NOT EXISTS ix_designs_filename_desc ON designs (
    filename COLLATE NOCASE DESC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    id ASC,
    image_tags_verified,
    stitching_tags_verified,
    filepath
);

CREATE INDEX IF NOT EXISTS ix_designs_date_added_asc ON designs (
    COALESCE(date_added, '') ASC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_date_added_desc ON designs (
    COALESCE(date_added, '') DESC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_date_updated_asc ON designs (
    COALESCE(date_updated, date_added, '') ASC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_date_updated_desc ON designs (
    COALESCE(date_updated, date_added, '') DESC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_rating_asc ON designs (
    COALESCE(rating, -1) ASC,
    filename COLLATE NOCASE ASC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_rating_desc ON designs (
    COALESCE(rating, -1) DESC,
    filename COLLATE NOCASE ASC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_stitched_asc ON designs (
    is_stitched ASC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

CREATE INDEX IF NOT EXISTS ix_designs_stitched_desc ON designs (
    is_stitched DESC,
    SUBSTR(filepath, 1, LENGTH(filepath) - LENGTH(filename)) COLLATE NOCASE ASC,
    filename COLLATE NOCASE ASC,
    id ASC
);

ANALYZE designs;
