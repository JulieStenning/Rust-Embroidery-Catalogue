// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::de::{self, Deserializer};
use serde::Deserialize;
use sqlx::{QueryBuilder, Sqlite};

fn deserialize_optional_string_or_bool<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    struct StringOrBool;

    impl<'de> de::Visitor<'de> for StringOrBool {
        type Value = Option<String>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string, boolean, or null")
        }

        fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            if v {
                Ok(Some("all".to_string()))
            } else {
                Ok(Some("off".to_string()))
            }
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(Some(v.to_string()))
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(Some(v))
        }

        fn visit_none<E>(self) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(None)
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(None)
        }

        fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_any(self)
        }
    }

    deserializer.deserialize_option(StringOrBool)
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct BrowseAdditionalFiltersPayload {
    pub designer_filters: Option<Vec<String>>,
    pub image_tag_filters: Option<Vec<String>>,
    pub stitching_tag_filters: Option<Vec<String>>,
    pub source_filters: Option<Vec<String>>,
    pub hoop_size: Option<String>,
    pub min_width: Option<f64>,
    pub max_width: Option<f64>,
    pub min_height: Option<f64>,
    pub max_height: Option<f64>,
    pub min_rating: Option<i64>,
    pub stitched_status: Option<String>,
    /// Attention filter mode:
    /// - "all": designs with no stored preview (`image_data IS NULL`)
    /// - "cannot_draw": stitch designs that failed preview generation (`is_master_only = 0 AND image_data IS NULL`)
    /// - "exceeds_hoop": designs that could not be drawn because they exceed the hoop (`preview_error = 'design_exceeds_hoop'`)
    /// - "master_only": master files without machine sewing files (`is_master_only = 1`)
    /// - "off" / empty / None: no attention filter applied
    #[serde(default, deserialize_with = "deserialize_optional_string_or_bool")]
    pub needs_attention: Option<String>,
    pub image_tag_verification: Option<String>,
    pub stitching_tag_verification: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct GetDesignsPayload {
    pub q: Option<String>,
    pub search_file_name: Option<bool>,
    pub search_tags: Option<bool>,
    pub search_folder_name: Option<bool>,
    pub unverified_only: Option<bool>,
    pub verification_status: Option<String>,
    /// Archive visibility filter: `"active"` (default, hides archived),
    /// `"archived"` (archived only), or `"all"` (both active and archived).
    pub archive_status: Option<String>,
    pub additional_filters: Option<BrowseAdditionalFiltersPayload>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub sort_by: Option<String>,
    pub sort_dir: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneralSearchToken {
    pub text: String,
    /// SQLite LIKE fragment with glob semantics applied (see `like_pattern`).
    /// Lowercased so it can be bound directly against `LOWER(...)` columns.
    pub pattern: String,
    pub phrase: bool,
    pub exclude: bool,
    pub is_extension: bool,
    pub extension: Option<String>,
}

/// Sentinel for the hoop browse filter: selecting it matches designs whose
/// minimum fitting hoop could not be calculated (`designs.hoop_id IS NULL`).
/// Must stay in sync with `HOOP_UNKNOWN_FILTER` in
/// `frontend/src/lib/utils/hoopConstants.js`.
const HOOP_UNKNOWN_SENTINEL: &str = "__hoop_unknown__";

pub(crate) fn push_where_clause(query_builder: &mut QueryBuilder<Sqlite>, has_where: &mut bool) {
    if *has_where {
        query_builder.push(" AND ");
    } else {
        query_builder.push(" WHERE ");
        *has_where = true;
    }
}

const FOLDER_SORT_EXPR: &str =
    "SUBSTR(d.filepath, 1, LENGTH(d.filepath) - LENGTH(d.filename)) COLLATE NOCASE";

/// Map the frontend's browse sort selection to a deterministic SQL ORDER BY
/// clause. Each primary sort uses a hardcoded secondary/tertiary tiebreaker
/// ending in `d.id ASC` to keep pagination and detail Prev/Next navigation stable.
pub(crate) fn browse_sort_clause(sort_by: Option<&str>, sort_dir: Option<&str>) -> String {
    let direction = match sort_dir {
        Some(dir) if dir.eq_ignore_ascii_case("desc") => "DESC",
        _ => "ASC",
    };

    match sort_by {
        // Rating -> Name (A-Z) -> Folder (A-Z) -> id
        Some(sort) if sort.eq_ignore_ascii_case("rating") => format!(
            "COALESCE(d.rating, -1) {direction}, d.filename COLLATE NOCASE ASC, {FOLDER_SORT_EXPR} ASC, d.id ASC"
        ),
        // Stitched -> Folder (A-Z) -> Name (A-Z) -> id
        Some(sort) if sort.eq_ignore_ascii_case("stitched") => format!(
            "d.is_stitched {direction}, {FOLDER_SORT_EXPR} ASC, d.filename COLLATE NOCASE ASC, d.id ASC"
        ),
        // Folder -> Name (A-Z) -> id (secondary sort stays A-Z even when folders are DESC)
        Some(sort) if sort.eq_ignore_ascii_case("folder") => format!(
            "{FOLDER_SORT_EXPR} {direction}, d.filename COLLATE NOCASE ASC, d.id ASC"
        ),
        // Date Added -> Folder (A-Z) -> Name (A-Z) -> id
        Some(sort) if sort.eq_ignore_ascii_case("date_added") => format!(
            "COALESCE(d.date_added, '') {direction}, {FOLDER_SORT_EXPR} ASC, d.filename COLLATE NOCASE ASC, d.id ASC"
        ),
        // Date Updated -> Folder (A-Z) -> Name (A-Z) -> id
        Some(sort) if sort.eq_ignore_ascii_case("date_updated") => format!(
            "COALESCE(d.date_updated, d.date_added, '') {direction}, {FOLDER_SORT_EXPR} ASC, d.filename COLLATE NOCASE ASC, d.id ASC"
        ),
        // Default Name sort: Name -> Folder (A-Z) -> id
        _ => format!(
            "d.filename COLLATE NOCASE {direction}, {FOLDER_SORT_EXPR} ASC, d.id ASC"
        ),
    }
}

/// Push the filter predicates shared by the COUNT, page-id, and aggregate
/// queries. Every tag predicate uses a `d.id IN (SELECT ...)` subquery, so the
/// outer `design_tags`/`tags` join is only needed for aggregation, never for
/// filtering — which is what lets the COUNT and page-id queries stay cheap.
pub(crate) fn push_browse_filters(
    query_builder: &mut QueryBuilder<Sqlite>,
    payload: &GetDesignsPayload,
) {
    let mut has_where = false;

    let q_trimmed = payload
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(q) = q_trimmed {
        let search_file = payload.search_file_name.unwrap_or(true);
        let search_tags = payload.search_tags.unwrap_or(true);
        let search_folder = payload.search_folder_name.unwrap_or(true);
        let general_groups = parse_general_search_groups(q);

        if search_file || search_tags || search_folder {
            push_where_clause(query_builder, &mut has_where);
            push_general_search_clause(
                query_builder,
                search_file,
                search_tags,
                search_folder,
                &general_groups,
            );
        } else {
            // The user typed a query but scoped it to no fields at all, so no
            // design can match. Without this the query would be ignored and the
            // whole library returned, which contradicts the documented
            // "untick all -> no matching results" behaviour.
            push_where_clause(query_builder, &mut has_where);
            query_builder.push("0 = 1");
        }
    }

    match payload
        .archive_status
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("all") => {}
        Some("archived") => {
            push_where_clause(query_builder, &mut has_where);
            query_builder.push("COALESCE(d.is_archived, 0) = 1");
        }
        _ => {
            push_where_clause(query_builder, &mut has_where);
            query_builder.push("COALESCE(d.is_archived, 0) = 0");
        }
    }

    if let Some(ref status) = payload.verification_status {
        match status.trim().to_ascii_lowercase().as_str() {
            "unverified" => {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("(d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)");
            }
            "verified" => {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("(d.image_tags_verified = 1 AND d.stitching_tags_verified = 1)");
            }
            "partial" => {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("(d.image_tags_verified != d.stitching_tags_verified)");
            }
            _ => {}
        }
    } else if payload.unverified_only.unwrap_or(false) {
        push_where_clause(query_builder, &mut has_where);
        query_builder.push("(d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)");
    }

    if let Some(ref filters) = payload.additional_filters {
        let designer_filters = filters.designer_filters.as_deref().unwrap_or(&[]);
        if !designer_filters.is_empty() {
            push_where_clause(query_builder, &mut has_where);
            let has_unknown = designer_filters
                .iter()
                .any(|v| v.trim().eq_ignore_ascii_case("unknown"));
            let named_designers: Vec<&str> = designer_filters
                .iter()
                .map(|v| v.trim())
                .filter(|v| !v.eq_ignore_ascii_case("unknown") && !v.is_empty())
                .collect();

            if has_unknown && named_designers.is_empty() {
                query_builder.push("(d.designer_id IS NULL OR d.designer_id IN (SELECT id FROM designers WHERE LOWER(name) = 'unknown'))");
            } else if has_unknown {
                query_builder.push(
                    "(d.designer_id IS NULL OR d.designer_id IN (SELECT id FROM designers WHERE ",
                );
                for (index, value) in named_designers.iter().enumerate() {
                    if index > 0 {
                        query_builder.push(" OR ");
                    }
                    query_builder.push("LOWER(name) = ");
                    query_builder.push_bind(value.to_lowercase());
                }
                query_builder.push(" OR LOWER(name) = 'unknown'))");
            } else {
                query_builder.push("d.designer_id IN (SELECT id FROM designers WHERE ");
                for (index, value) in named_designers.iter().enumerate() {
                    if index > 0 {
                        query_builder.push(" OR ");
                    }
                    query_builder.push("LOWER(name) = ");
                    query_builder.push_bind(value.to_lowercase());
                }
                query_builder.push(")");
            }
        }

        let image_tag_filters = filters.image_tag_filters.as_deref().unwrap_or(&[]);
        if !image_tag_filters.is_empty() {
            push_where_clause(query_builder, &mut has_where);
            query_builder.push("d.id IN (");
            query_builder.push(
                "SELECT design_id FROM design_tags JOIN tags ON tags.id = design_tags.tag_id WHERE ",
            );
            query_builder.push("lower(COALESCE(tags.tag_group, '')) != 'stitching' AND (");
            for (index, value) in image_tag_filters.iter().enumerate() {
                if index > 0 {
                    query_builder.push(" OR ");
                }
                query_builder.push("LOWER(tags.description) = ");
                query_builder.push_bind(value.trim().to_lowercase());
            }
            query_builder.push(")");
            query_builder.push(")");
        }

        let stitching_tag_filters = filters.stitching_tag_filters.as_deref().unwrap_or(&[]);
        if !stitching_tag_filters.is_empty() {
            push_where_clause(query_builder, &mut has_where);
            query_builder.push("d.id IN (");
            query_builder.push(
                "SELECT design_id FROM design_tags JOIN tags ON tags.id = design_tags.tag_id WHERE ",
            );
            query_builder.push("lower(COALESCE(tags.tag_group, '')) = 'stitching' AND (");
            for (index, value) in stitching_tag_filters.iter().enumerate() {
                if index > 0 {
                    query_builder.push(" OR ");
                }
                query_builder.push("LOWER(tags.description) = ");
                query_builder.push_bind(value.trim().to_lowercase());
            }
            query_builder.push(")");
            query_builder.push(")");
        }

        let source_filters = filters.source_filters.as_deref().unwrap_or(&[]);
        if !source_filters.is_empty() {
            push_where_clause(query_builder, &mut has_where);
            let has_unknown = source_filters
                .iter()
                .any(|v| v.trim().eq_ignore_ascii_case("unknown"));
            let named_sources: Vec<&str> = source_filters
                .iter()
                .map(|v| v.trim())
                .filter(|v| !v.eq_ignore_ascii_case("unknown") && !v.is_empty())
                .collect();

            if has_unknown && named_sources.is_empty() {
                query_builder.push("(d.source_id IS NULL OR d.source_id IN (SELECT id FROM sources WHERE LOWER(name) = 'unknown'))");
            } else if has_unknown {
                query_builder
                    .push("(d.source_id IS NULL OR d.source_id IN (SELECT id FROM sources WHERE ");
                for (index, value) in named_sources.iter().enumerate() {
                    if index > 0 {
                        query_builder.push(" OR ");
                    }
                    query_builder.push("LOWER(name) = ");
                    query_builder.push_bind(value.to_lowercase());
                }
                query_builder.push(" OR LOWER(name) = 'unknown'))");
            } else {
                query_builder.push("d.source_id IN (SELECT id FROM sources WHERE ");
                for (index, value) in named_sources.iter().enumerate() {
                    if index > 0 {
                        query_builder.push(" OR ");
                    }
                    query_builder.push("LOWER(name) = ");
                    query_builder.push_bind(value.to_lowercase());
                }
                query_builder.push(")");
            }
        }

        if let Some(ref hoop_size) = filters.hoop_size {
            let hoop_size_trimmed = hoop_size.trim();
            if hoop_size_trimmed == HOOP_UNKNOWN_SENTINEL {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.hoop_id IS NULL");
            } else if !hoop_size_trimmed.is_empty() {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.hoop_id IN (SELECT id FROM hoops WHERE LOWER(name) = ");
                query_builder.push_bind(hoop_size_trimmed.to_lowercase());
                query_builder.push(")");
            }
        }

        match (filters.min_width, filters.max_width) {
            (Some(min), Some(max)) => {
                let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.width_mm IS NOT NULL AND d.width_mm >= ");
                query_builder.push_bind(lo.max(0.0));
                query_builder.push(" AND d.width_mm <= ");
                query_builder.push_bind(hi.max(0.0));
            }
            (Some(min), None) => {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.width_mm IS NOT NULL AND d.width_mm >= ");
                query_builder.push_bind(min.max(0.0));
            }
            (None, Some(max)) => {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.width_mm IS NOT NULL AND d.width_mm >= 0 AND d.width_mm <= ");
                query_builder.push_bind(max.max(0.0));
            }
            (None, None) => {}
        }

        match (filters.min_height, filters.max_height) {
            (Some(min), Some(max)) => {
                let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.height_mm IS NOT NULL AND d.height_mm >= ");
                query_builder.push_bind(lo.max(0.0));
                query_builder.push(" AND d.height_mm <= ");
                query_builder.push_bind(hi.max(0.0));
            }
            (Some(min), None) => {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.height_mm IS NOT NULL AND d.height_mm >= ");
                query_builder.push_bind(min.max(0.0));
            }
            (None, Some(max)) => {
                push_where_clause(query_builder, &mut has_where);
                query_builder
                    .push("d.height_mm IS NOT NULL AND d.height_mm >= 0 AND d.height_mm <= ");
                query_builder.push_bind(max.max(0.0));
            }
            (None, None) => {}
        }

        if let Some(min_rating) = filters.min_rating {
            if min_rating >= 1 {
                push_where_clause(query_builder, &mut has_where);
                query_builder.push("d.rating >= ");
                query_builder.push_bind(min_rating);
            }
        }

        if let Some(ref stitched_status) = filters.stitched_status {
            let stitched_status_trimmed = stitched_status.trim();
            if !stitched_status_trimmed.is_empty() && stitched_status_trimmed != "all" {
                push_where_clause(query_builder, &mut has_where);
                if stitched_status_trimmed == "yes" {
                    query_builder.push("d.is_stitched = 1");
                } else {
                    query_builder.push("d.is_stitched = 0");
                }
            }
        }

        if let Some(ref attention) = filters.needs_attention {
            let attention_trimmed = attention.trim().to_ascii_lowercase();
            match attention_trimmed.as_str() {
                "all" => {
                    push_where_clause(query_builder, &mut has_where);
                    query_builder.push("d.image_data IS NULL");
                }
                "cannot_draw" => {
                    push_where_clause(query_builder, &mut has_where);
                    // Keep COALESCE around is_master_only so SQLite uses the partial
                    // index `ix_designs_image_data_null` instead of scanning nearly
                    // the entire table via `ix_designs_is_master_only` (is_master_only = 0).
                    query_builder
                        .push("COALESCE(d.is_master_only, 0) = 0 AND d.image_data IS NULL");
                }
                "exceeds_hoop" => {
                    push_where_clause(query_builder, &mut has_where);
                    query_builder.push("d.preview_error = 'design_exceeds_hoop'");
                }
                "master_only" => {
                    push_where_clause(query_builder, &mut has_where);
                    // `is_master_only` is NOT NULL DEFAULT 0 with an index
                    // (`ix_designs_is_master_only`). Avoid wrapping it in COALESCE
                    // so SQLite performs an index SEARCH instead of a full table scan.
                    query_builder.push("d.is_master_only = 1");
                }
                _ => {}
            }
        }

        if let Some(ref img_ver) = filters.image_tag_verification {
            match img_ver.trim().to_ascii_lowercase().as_str() {
                "verified" => {
                    push_where_clause(query_builder, &mut has_where);
                    query_builder.push("d.image_tags_verified = 1");
                }
                "unverified" => {
                    push_where_clause(query_builder, &mut has_where);
                    query_builder.push("d.image_tags_verified = 0");
                }
                _ => {}
            }
        }

        if let Some(ref stitch_ver) = filters.stitching_tag_verification {
            match stitch_ver.trim().to_ascii_lowercase().as_str() {
                "verified" => {
                    push_where_clause(query_builder, &mut has_where);
                    query_builder.push("d.stitching_tags_verified = 1");
                }
                "unverified" => {
                    push_where_clause(query_builder, &mut has_where);
                    query_builder.push("d.stitching_tags_verified = 0");
                }
                _ => {}
            }
        }
    }
}

pub(crate) fn parse_general_search_groups(query: &str) -> Vec<Vec<GeneralSearchToken>> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let mut groups = Vec::new();
    let mut current_group = Vec::new();
    let mut buffer = String::new();
    let mut in_quotes = false;

    for ch in trimmed.chars() {
        match ch {
            '"' => {
                buffer.push(ch);
                in_quotes = !in_quotes;
            }
            ' ' | '\t' | '\n' if !in_quotes => {
                let token = buffer.trim();
                if !token.is_empty() {
                    if token.eq_ignore_ascii_case("OR") {
                        if !current_group.is_empty() {
                            groups.push(std::mem::take(&mut current_group));
                        }
                    } else {
                        current_group.push(parse_general_token(token));
                    }
                    buffer.clear();
                }
            }
            _ => buffer.push(ch),
        }
    }

    if !buffer.trim().is_empty() {
        let token = buffer.trim();
        if token.eq_ignore_ascii_case("OR") {
            if !current_group.is_empty() {
                groups.push(std::mem::take(&mut current_group));
            }
        } else {
            current_group.push(parse_general_token(token));
        }
    }

    if !current_group.is_empty() {
        groups.push(current_group);
    }

    groups
}

pub(crate) const UNAMBIGUOUS_EXTENSIONS: &[&str] = &[
    "pes", "jef", "dst", "exp", "vip", "vp3", "hus", "xxx", "pec", "sew", "shv", "csd", "eof",
    "ecf", "emb", "jan", "vp4", "edo", "pcs",
];

pub(crate) const AMBIGUOUS_EXTENSIONS: &[&str] = &["art", "be"];

pub(crate) fn parse_general_token(raw: &str) -> GeneralSearchToken {
    let trimmed = raw.trim();
    let mut exclude = false;
    let mut text = trimmed;

    if let Some(stripped) = trimmed.strip_prefix('-') {
        exclude = true;
        text = stripped;
    }

    let phrase = text.starts_with('"') && text.ends_with('"') || text.contains('"');
    let normalized = text.trim_matches('"').trim();

    let mut is_extension = false;
    let mut extension: Option<String> = None;
    let mut final_text = normalized.to_string();

    // 1. Explicit extension wildcards or prefixes: *.pes, *.hus, .pes, .jef
    if (normalized.starts_with('*') || normalized.starts_with('.'))
        && normalized.len() > 1
        && !normalized.contains(' ')
    {
        let candidate = normalized
            .trim_start_matches('*')
            .trim_start_matches('.')
            .trim()
            .to_ascii_lowercase();
        if !candidate.is_empty()
            && candidate.len() <= 5
            && candidate.chars().all(|c| c.is_ascii_alphanumeric())
        {
            is_extension = true;
            extension = Some(candidate.clone());
            final_text = candidate;
        }
    } else if !normalized.contains('.') && !normalized.contains('*') && !normalized.contains(' ') {
        // 2. Bare unambiguous format names (Option B: pes, jef, dst, etc.)
        let lower = normalized.to_ascii_lowercase();
        if UNAMBIGUOUS_EXTENSIONS.contains(&lower.as_str()) {
            is_extension = true;
            extension = Some(lower);
        }
        // Ambiguous formats ("art", "be") remain general search keywords.
    } else if normalized.contains('.') {
        // 3. Compound filenames with extension: e.g. Cake 3.jef, flower*.pes, daisy.eof
        if let Some(dot_pos) = normalized.rfind('.') {
            let ext_candidate = normalized[dot_pos + 1..].trim().to_ascii_lowercase();
            if !ext_candidate.is_empty()
                && ext_candidate.len() <= 5
                && ext_candidate.chars().all(|c| c.is_ascii_alphanumeric())
                && (UNAMBIGUOUS_EXTENSIONS.contains(&ext_candidate.as_str())
                    || AMBIGUOUS_EXTENSIONS.contains(&ext_candidate.as_str()))
            {
                extension = Some(ext_candidate);
            }
        }
    }

    GeneralSearchToken {
        text: final_text,
        pattern: like_pattern(normalized),
        phrase,
        exclude,
        is_extension,
        extension,
    }
}

/// Build a SQLite LIKE fragment from a user term using glob semantics.
///
/// - A bare term (no `*`) matches as a substring: `Sig4` → `%sig4%`.
/// - A `*` acts as `%` (zero-or-more characters) and un-anchors the edge it
///   touches:
///   - `Sig4*` → `sig4%` (starts with "Sig4")
///   - `*Sig4` → `%sig4` (ends with "Sig4")
///   - `*Sig4*` → `%sig4%` (contains "Sig4")
///   - `*.hus` → `%.hus` (ends with the ".hus" extension)
pub(crate) fn like_pattern(term: &str) -> String {
    let lower = term.to_lowercase();
    if lower.contains('*') {
        lower.replace('*', "%")
    } else {
        format!("%{lower}%")
    }
}

/// Folder-name search matches the canonical relative `filepath` directly.
pub(crate) fn library_folder_sql_expr(column: &str) -> String {
    column.to_string()
}

pub(crate) fn push_general_search_clause(
    query_builder: &mut QueryBuilder<Sqlite>,
    search_file: bool,
    search_tags: bool,
    search_folder: bool,
    general_groups: &[Vec<GeneralSearchToken>],
) {
    if general_groups.is_empty() {
        return;
    }

    query_builder.push("(");
    for (group_index, group_tokens) in general_groups.iter().enumerate() {
        if group_index > 0 {
            query_builder.push(" OR ");
        }

        if group_tokens.is_empty() {
            continue;
        }

        query_builder.push("(");
        for (token_index, token) in group_tokens.iter().enumerate() {
            if token_index > 0 {
                query_builder.push(" AND ");
            }

            let pattern = token.pattern.clone();
            // Wrap the whole per-token clause in parentheses: without them the
            // token's internal `file OR tags OR folder` alternatives would be
            // split by SQLite's operator precedence (AND binds tighter than OR),
            // so `word1 word2` would behave as `word1 OR word2`.
            query_builder.push("(");
            if token.exclude {
                query_builder.push("NOT (");
            }

            // When both file name and folder name are searched with an unanchored
            // non-extension pattern (`%term%` / `%term`), `d.filepath` already
            // contains `d.filename`, so a single `LOWER(d.filepath) LIKE ?`
            // predicate is mathematically equivalent and lets SQLite scan the
            // compact 3-column covering index `ix_designs_filepath_lower` instead
            // of a much larger multi-column sort index.
            let collapse_file_into_folder = search_file
                && search_folder
                && token.extension.is_none()
                && pattern.starts_with('%');

            let mut added = false;
            if search_file && !collapse_file_into_folder {
                if let Some(ref ext) = token.extension {
                    if token.is_extension {
                        // Pure extension filter (e.g. *.pes, .pes, or bare pes)
                        query_builder.push("(LOWER(d.filename) LIKE ");
                        query_builder.push_bind(pattern.clone());
                        query_builder.push(" OR EXISTS (SELECT 1 FROM design_files df WHERE df.design_id = d.id AND df.extension = ");
                        query_builder.push_bind(ext.clone());
                        query_builder.push("))");
                    } else {
                        // Compound filename with extension (e.g. Cake 3.jef, flower*.pes)
                        query_builder.push("(LOWER(d.filename) LIKE ");
                        query_builder.push_bind(pattern.clone());
                        query_builder.push(" OR EXISTS (SELECT 1 FROM design_files df WHERE df.design_id = d.id AND LOWER(df.filename) LIKE ");
                        query_builder.push_bind(pattern.clone());
                        query_builder.push("))");
                    }
                } else {
                    query_builder.push("LOWER(d.filename) LIKE ");
                    query_builder.push_bind(pattern.clone());
                }
                added = true;
            }

            if search_tags {
                if added {
                    query_builder.push(" OR ");
                }
                query_builder.push("d.id IN (SELECT design_id FROM design_tags JOIN tags ON tags.id = design_tags.tag_id WHERE LOWER(tags.description) LIKE ");
                query_builder.push_bind(pattern.clone());
                query_builder.push(")");
                added = true;
            }

            if search_folder {
                if added {
                    query_builder.push(" OR ");
                }
                let folder_expr = library_folder_sql_expr("d.filepath");
                let folder_search_sql = format!("LOWER({folder_expr}) LIKE ");
                query_builder.push(&folder_search_sql);
                query_builder.push_bind(pattern);
            }

            if token.exclude {
                query_builder.push(")");
            }
            query_builder.push(")");
        }
        query_builder.push(")");
    }
    query_builder.push(")");
}
