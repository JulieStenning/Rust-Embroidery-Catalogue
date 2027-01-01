// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::error::AppError;
use crate::services::auto_tagging::{TagBatchEntry, TagComputeResult, TaggingModeOptions};
use crate::services::design_metadata;
use crate::services::gemini_client::GeminiClient;
use crate::services::stitch_identifier;
use serde::{Deserialize, Serialize};
use sqlx::{QueryBuilder, Row, Sqlite, SqlitePool};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::task::JoinSet;
use tokio::time::interval;

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
static BACKFILL_RUNNING: AtomicBool = AtomicBool::new(false);

/// RAII guard to ensure `BACKFILL_RUNNING` is reset even if backfill fails or panics.
pub struct BackfillRunningGuard;

impl BackfillRunningGuard {
    pub fn new() -> Self {
        BACKFILL_RUNNING.store(true, Ordering::SeqCst);
        Self
    }
}

impl Default for BackfillRunningGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for BackfillRunningGuard {
    fn drop(&mut self) {
        BACKFILL_RUNNING.store(false, Ordering::SeqCst);
    }
}

/// Returns true if a batch/backfill operation is actively running.
pub fn is_backfill_running() -> bool {
    BACKFILL_RUNNING.load(Ordering::SeqCst)
}

const TAG_ACTION_UNTAGGED: &str = "tag_untagged";
const TAG_ACTION_RETAG_ALL: &str = "retag_all";
const TAG_ACTION_RETAG_ALL_UNVERIFIED: &str = "retag_all_unverified";
// Per-mode Gemini Vision scopes (tracking columns `vision_ai_*`).
const TAG_ACTION_RETAG_VISION_NOT_ANALYZED: &str = "retag_all_vision_not_analyzed";
const TAG_ACTION_RETAG_VISION_NO_MATCH: &str = "retag_all_vision_no_match";
const TAG_ACTION_RETAG_VISION_ANALYZED: &str = "retag_all_vision_analyzed";
/// Merge strategies for existing image-group tags during a tagging run.
/// `add` keeps existing tags and appends newly discovered ones; `reset`
/// re-derives the image tag set from scratch. Non-image and manually-added
/// tags are never touched.
const TAG_MERGE_ADD: &str = "add";
const TAG_MERGE_RESET: &str = "reset";
const DEFAULT_BATCH_SIZE: i64 = 100;
const DEFAULT_COMMIT_EVERY: i64 = 100;
#[cfg(test)]
const LOG_DIR: &str = "logs";
const ERROR_LOG_FILE: &str = "backfill_errors.log";
const INFO_LOG_FILE: &str = "backfill_info.log";

#[derive(Debug, Clone, Deserialize)]
pub struct UnifiedBackfillRequest {
    pub actions: Option<UnifiedBackfillActions>,
    pub batch_size: Option<i64>,
    pub commit_every: Option<i64>,
    pub workers: Option<i64>,
    pub delay_seconds: Option<f64>,
    pub vision_delay_seconds: Option<f64>,
    /// When `true`, archived designs (`is_archived = 1`) are included in the
    /// backfill run. Defaults to `false` (archived designs are skipped).
    #[serde(default)]
    pub include_archived: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UnifiedBackfillActions {
    pub tagging: Option<TaggingActionOptions>,
    pub stitching: Option<StitchingActionOptions>,
    pub images: Option<ImageActionOptions>,
    pub color_counts: Option<ColorCountsActionOptions>,
    pub hoop_dimensions: Option<HoopDimensionsActionOptions>,
    pub fingerprinting: Option<FingerprintActionOptions>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaggingActionOptions {
    pub action: Option<String>,
    /// Tagging modes to run: `"path_rule"` (File & Folder Rules) and/or `"ai_vision"`
    /// (Gemini Vision). Gemini Vision additionally requires a configured Google API key.
    pub modes: Option<Vec<String>>,
    /// How existing image-group tags are handled: `"add"` (append only, keep
    /// existing) or `"reset"` (clear and re-tag). Non-image / manually-added
    /// tags are never touched. Defaults to `"reset"`.
    pub merge_mode: Option<String>,
    /// When `true`, human-verified designs (`image_tags_verified = 1`) are
    /// excluded from the tagging candidate pool. Defaults to `true`.
    pub exclude_verified: Option<bool>,
    /// Optional absolute folder path to scope the run to (must be under the
    /// designs library root). When set, only designs whose stored filepath is
    /// under this folder are processed.
    pub folder_path: Option<String>,
    /// Optional list of absolute folder paths scoping the run (each must be
    /// under the designs library root). When set, designs under ANY of these
    /// folders are processed (a union). Takes precedence over `folder_path`
    /// when both are supplied.
    pub folder_paths: Option<Vec<String>>,
    /// Whether `folder_path`/`folder_paths` also includes nested subfolders.
    /// Defaults to `true`.
    pub include_subfolders: Option<bool>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StitchingActionOptions {
    /// Values: "none", "unverified", or "all". Controls whether stitching
    /// tags are cleared before re-detection and which designs are affected.
    pub clear_stitching_mode: Option<String>,
    pub enabled: Option<bool>,
    /// When true, only designs with no stored preview (`image_data IS NULL`) are
    /// processed — the "missing previews" population scope on the Maintenance tab.
    pub missing_previews_only: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImageActionOptions {
    pub redo: Option<bool>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ColorCountsActionOptions {
    pub enabled: Option<bool>,
    /// When true, only designs with no stored preview (`image_data IS NULL`) are
    /// processed — the "missing previews" population scope on the Maintenance tab.
    pub missing_previews_only: Option<bool>,
    /// When true, recompute & overwrite the values for every row in the selected
    /// population (ignore the "value is NULL" gap predicate). Used by the
    /// "Entire catalogue" Maintenance scope; combined Tagging runs keep it unset.
    pub overwrite: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HoopDimensionsActionOptions {
    pub enabled: Option<bool>,
    /// When true, only designs with no stored preview (`image_data IS NULL`) are
    /// processed — the "missing previews" population scope on the Maintenance tab.
    pub missing_previews_only: Option<bool>,
    /// When true, recompute & overwrite the values for every row in the selected
    /// population (ignore the "value is NULL" gap predicate). Used by the
    /// "Entire catalogue" Maintenance scope; combined Tagging runs keep it unset.
    pub overwrite: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FingerprintActionOptions {
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnifiedBackfillSummary {
    pub processed: i64,
    pub errors: i64,
    pub stopped: bool,
    pub actions: Vec<String>,
    pub commit_every: i64,
    pub batch_size: i64,
    pub workers: i64,
    /// Number of stitching-tag rows in `design_tags` before the run started.
    pub stitching_tag_count_before: i64,
    /// Number of stitching-tag rows in `design_tags` after the run finished.
    pub stitching_tag_count_after: i64,
    /// Number of image-tag rows (design-subject tags in the `image` tag group) in
    /// `design_tags` before the run started.
    pub image_tag_count_before: i64,
    /// Number of image-tag rows (design-subject tags in the `image` tag group) in
    /// `design_tags` after the run finished.
    pub image_tag_count_after: i64,
    /// Number of designs with no stored preview (`image_data IS NULL`) before the run started.
    pub missing_preview_count_before: i64,
    /// Number of designs with no stored preview (`image_data IS NULL`) after the run finished.
    pub missing_preview_count_after: i64,
}

/// Live progress streamed to the frontend during a unified backfill run so the
/// Batch Operations screen can show a "Processed N designs — `<action>`…" message
/// that updates after each commit. `stage` is one of `started`,
/// `batch_committed`, `stopped` or `completed`.
#[derive(Debug, Clone, Serialize)]
pub struct BackfillProgress {
    pub stage: String,
    pub processed: i64,
    pub errors: i64,
    pub current_action: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StopBackfillResult {
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackfillLogEntry {
    pub level: String,
    pub message: String,
}

pub fn request_stop() -> StopBackfillResult {
    let already = STOP_REQUESTED.swap(true, Ordering::SeqCst);
    StopBackfillResult {
        status: if already {
            "already_stopping".to_string()
        } else {
            "stopping".to_string()
        },
    }
}

pub fn clear_stop_signal() {
    STOP_REQUESTED.store(false, Ordering::SeqCst);
}

/// Check whether a stop has been requested.  Used by sibling backfill modules
/// (e.g., `fingerprint`) that share the same atomic flag.
pub fn is_stop_requested() -> bool {
    STOP_REQUESTED.load(Ordering::SeqCst)
}

/// Low-level setter for the stop flag, exposed for use by sibling modules
/// that share this flag.  Prefer `request_stop()` for normal use.
pub fn stop_requested_store(value: bool) {
    STOP_REQUESTED.store(value, Ordering::SeqCst);
}

/// Build and forward a [`BackfillProgress`] snapshot to the caller's callback.
/// `processed`/`errors` are passed by value so the helper does not borrow the
/// counters and therefore never blocks their mutation between commits.
fn emit_progress(
    progress: &mut (dyn FnMut(BackfillProgress) + Send),
    stage: &str,
    current_action: &str,
    processed: i64,
    errors: i64,
) {
    progress(BackfillProgress {
        stage: stage.to_string(),
        processed,
        errors,
        current_action: current_action.to_string(),
    });
}

pub async fn run_unified_backfill(
    pool: &SqlitePool,
    request: UnifiedBackfillRequest,
    has_api_key: bool,
) -> Result<UnifiedBackfillSummary, AppError> {
    run_unified_backfill_with_progress(pool, request, has_api_key, None, &mut |_| {}).await
}

/// Same as [`run_unified_backfill`], but streams live [`BackfillProgress`]
/// updates to `progress` (e.g. after each commit) so the UI can display a
/// running status message, and accepts the actual API key (`api_key`) used to
/// drive real Gemini Vision calls when present. Callers that do not need live
/// progress or AI tagging can use the plain [`run_unified_backfill`] wrapper.
pub async fn run_unified_backfill_with_progress(
    pool: &SqlitePool,
    request: UnifiedBackfillRequest,
    has_api_key: bool,
    api_key: Option<String>,
    progress: &mut (dyn FnMut(BackfillProgress) + Send),
) -> Result<UnifiedBackfillSummary, AppError> {
    let _guard = BackfillRunningGuard::new();
    clear_stop_signal();
    truncate_logs_for_new_run()?;
    let stitching_tag_count_before = count_stitching_tags(pool).await?;
    let image_tag_count_before = count_image_tags(pool).await?;
    let include_archived = request.include_archived.unwrap_or(false);
    let missing_preview_count_before = count_missing_previews(pool, include_archived).await?;

    let actions = request.actions.unwrap_or(UnifiedBackfillActions {
        tagging: Some(TaggingActionOptions {
            action: Some(TAG_ACTION_UNTAGGED.to_string()),
            modes: Some(vec!["path_rule".to_string()]),
            merge_mode: None,
            exclude_verified: None,
            folder_path: None,
            folder_paths: None,
            include_subfolders: None,
            enabled: Some(true),
        }),
        stitching: None,
        images: None,
        color_counts: None,
        hoop_dimensions: None,
        fingerprinting: None,
    });

    let include_archived = request.include_archived.unwrap_or(false);

    // When this run carries maintenance actions (images / colour-counts /
    // hoop-dimensions) alongside an ENABLED tagging action, those maintenance
    // actions are bounded to the tagging action's candidate scope (mode + folder
    // union + verified exclusion). With no enabled tagging action, maintenance
    // runs over the entire catalogue.
    let maintenance_scope = match &actions.tagging {
        Some(tag) if tag.enabled.unwrap_or(true) => {
            let mode = normalize_tag_mode(tag.action.as_deref()).to_string();
            let folder_scopes = resolve_folder_scopes_from_options(
                tag.folder_paths.as_deref(),
                tag.folder_path.as_deref(),
            )?;
            Some(ScopedRun {
                mode,
                folder_scopes,
                include_subfolders: tag.include_subfolders.unwrap_or(true),
                exclude_verified: tag.exclude_verified.unwrap_or(true),
                include_archived,
            })
        }
        _ => None,
    };

    let batch_size = resolve_i64_option(
        request.batch_size,
        get_i64_setting(pool, "ai.batch_size").await?,
        DEFAULT_BATCH_SIZE,
        1,
        100_000,
    );
    let commit_every = resolve_i64_option(
        request.commit_every,
        get_i64_setting(pool, "ai.commit_every").await?,
        DEFAULT_COMMIT_EVERY,
        1,
        100_000,
    );
    // Whether the configured Gemini API key is on the free tier (user-declared in
    // Settings). Free-tier keys are rate-limited (~15 req/min, ~1,500/day), so when
    // the tier is free a blank workers/delay default to a conservative pair, and a
    // 429 is a hard stop (never retried) with a clear "wait" message.
    let free_tier = get_string_setting(pool, "ai.free_tier")
        .await?
        .map(|raw| {
            matches!(
                raw.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "y"
            )
        })
        .unwrap_or(false);
    let workers = resolve_i64_option(
        request.workers,
        get_i64_setting(pool, "ai.workers").await?,
        default_workers_for(free_tier),
        1,
        32,
    );
    let visual_ai_delay_seconds = resolve_f64_option(
        request.vision_delay_seconds,
        get_f64_setting(pool, "ai.delay").await?,
        default_delay_for(free_tier),
        0.0,
        120.0,
    );

    tracing::info!(
        "Backfill run started batch_size={} commit_every={} workers={} visual_ai_delay={} api_key={}",
        batch_size, commit_every, workers, visual_ai_delay_seconds, has_api_key
    );
    log_info(format!(
        "Run started batch_size={} commit_every={} workers={} visual_ai_delay={} api_key={}",
        batch_size, commit_every, workers, visual_ai_delay_seconds, has_api_key
    ));

    let mut processed: i64 = 0;
    let mut errors: i64 = 0;
    let mut actions_run: Vec<String> = Vec::new();
    let mut touched_design_ids = HashSet::<i64>::new();

    emit_progress(progress, "started", "backfill", processed, errors);

    if let Some(tagging_action) = actions.tagging {
        if tagging_action.enabled.unwrap_or(true) {
            actions_run.push("tagging".to_string());
            let mode = normalize_tag_mode(tagging_action.action.as_deref());
            let modes = normalize_modes(tagging_action.modes.as_deref(), has_api_key);
            let merge_mode = normalize_merge_mode(tagging_action.merge_mode.as_deref());
            // Exclude human-verified designs (image_tags_verified = 1) unless the
            // caller explicitly opts in. This protects reviewed tags from being
            // overwritten by an automated pass.
            let exclude_verified = tagging_action.exclude_verified.unwrap_or(true);
            // Validate + resolve the optional folder scopes once; an invalid or
            // out-of-bounds folder aborts the run before any design is touched.
            let folder_scopes = resolve_folder_scopes_from_options(
                tagging_action.folder_paths.as_deref(),
                tagging_action.folder_path.as_deref(),
            )?;
            let include_subfolders = tagging_action.include_subfolders.unwrap_or(true);
            let path_rule_enabled = modes.contains("path_rule");
            let visual_ai_enabled = modes.contains("ai_vision") && has_api_key;

            let image_tag_map = get_image_tag_lookup(pool).await?;
            let valid_descriptions = image_tag_map.keys().cloned().collect::<HashSet<String>>();
            let tag_synonyms_map = crate::services::tag_synonyms::get_synonym_lookup_map(pool)
                .await
                .unwrap_or_default();
            // Shared (read-only) data for the concurrent worker tasks.
            let image_map = Arc::new(image_tag_map);
            let valid = Arc::new(valid_descriptions);
            let synonyms = Arc::new(tag_synonyms_map);
            let pool_arc = Arc::new(pool.clone());
            // Build the Gemini client only when a non-empty API key is present;
            // otherwise Gemini Vision falls back to a local heuristic and never sleeps.
            let gemini = api_key
                .as_ref()
                .map(|key| key.trim().to_string())
                .filter(|key| !key.is_empty())
                .map(GeminiClient::new)
                .map(Arc::new);
            let mode_options = TaggingModeOptions {
                path_rule_enabled,
                visual_ai_enabled,
                visual_ai_delay_seconds,
                // Pace real Gemini network calls only; local-only modes never sleep.
                visual_ai_network: gemini.is_some() && visual_ai_enabled,
            };
            let workers_usize = workers.max(1) as usize;
            let commit_every_usize = commit_every.max(1) as usize;

            // Resolve the Gemini model up front (fail fast) so a configured model
            // that has been retired/removed is detected before any designs are
            // processed, rather than mid-run after thousands of calls.
            if gemini.is_some() && visual_ai_enabled {
                let configured_model = get_string_setting(pool, "ai.gemini_model").await?;
                if let Some(client) = gemini.as_deref() {
                    let resolved = client
                        .resolve_model(configured_model.as_deref(), visual_ai_enabled)
                        .await?;
                    log_info(format!("Tagging using Gemini model: {resolved}"));
                }
            }

            // Page through ALL matching designs in ascending-id batches of
            // `batch_size`, processing each batch with up to `workers` concurrent
            // tasks.
            let mut tagging_cursor: i64 = 0;
            loop {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    log_info("Stop signal observed during tagging loop".to_string());
                    break;
                }

                let design_ids = select_tagging_design_ids(
                    pool,
                    mode,
                    batch_size,
                    tagging_cursor,
                    exclude_verified,
                    &folder_scopes,
                    include_subfolders,
                    include_archived,
                )
                .await?;
                if design_ids.is_empty() {
                    break;
                }
                if let Some(last) = design_ids.last() {
                    tagging_cursor = *last;
                }

                // Run this batch's designs concurrently, bounded by `workers`.
                // Worker tasks only COMPUTE suggestions (read-only); the single
                // writer below applies them in one transaction per `commit_every`
                // so a 100k-design run makes ~100k/commit_every commits instead
                // of one autocommit per statement.
                let mut set = JoinSet::new();
                let mut remaining = design_ids.iter().copied();
                for _ in 0..workers_usize {
                    if let Some(design_id) = remaining.next() {
                        spawn_tagging_task(
                            &mut set,
                            design_id,
                            pool_arc.clone(),
                            valid.clone(),
                            synonyms.clone(),
                            mode_options,
                            gemini.clone(),
                        );
                    }
                }
                // Completed results (tags + per-mode AI flags) awaiting a batched write.
                let mut pending: Vec<TagBatchEntry> = Vec::new();
                // Join results, but keep the loop stop-interruptible so a Stop
                // request aborts the current batch immediately instead of
                // draining it. A short interval polls STOP_REQUESTED while
                // tasks are in flight (e.g. mid Gemini delay); on stop we
                // cancel every in-flight task and break. Suggestions that
                // already finished are flushed in a transaction right after the
                // loop, so nothing completed is lost.
                let mut stop_poll = interval(Duration::from_millis(100));
                loop {
                    tokio::select! {
                        biased;
                        _ = stop_poll.tick() => {
                            if STOP_REQUESTED.load(Ordering::SeqCst) {
                                set.abort_all();
                                log_info("Stop signal observed; aborting current tagging batch".to_string());
                                break;
                            }
                        }
                        joined = set.join_next() => {
                            match joined {
                                None => break, // batch fully drained
                                Some(joined) => {
                                    let before = processed;
                                    match joined {
                                        Ok((design_id, Ok(result))) => {
                                            touched_design_ids.insert(design_id);
                                            processed += 1;
                                            // Every processed design is committed (even a
                                            // no-match) so its per-mode AI flags are recorded.
                                            pending.push(TagBatchEntry {
                                                design_id,
                                                descriptions: result.descriptions,
                                                vision_ai_analyzed: result.vision_ai_analyzed,
                                                vision_ai_matched: result.vision_ai_matched,
                                            });
                                        }
                                        Ok((design_id, Err(error))) => {
                                            touched_design_ids.insert(design_id);
                                            processed += 1;
                                            if crate::services::gemini_client::is_rate_limit_error(&error) {
                                                // A 429/quota error is a run-level failure — every
                                                // remaining design would keep failing. Commit what
                                                // we already computed, then abort and point the
                                                // user at the log.
                                                flush_tagging_batch(
                                                    pool,
                                                    &image_map,
                                                    std::mem::take(&mut pending),
                                                    merge_mode,
                                                )
                                                .await?;
                                                log_error(format!(
                                                    "Tagging aborted on design_id={} due to Gemini rate limit: {error}",
                                                    design_id
                                                ));
                                                return Err(AppError::invalid_input(
                                                    free_tier_rate_limit_message(&error, free_tier),
                                                ));
                                            }
                                            errors += 1;
                                            log_error(format!(
                                                "Tagging failed design_id={} error={}",
                                                design_id, error
                                            ));
                                        }
                                        Err(join_err) => {
                                            errors += 1;
                                            log_error(format!("Tagging task failed: {join_err}"));
                                        }
                                    }
                                    if processed > before {
                                        emit_progress(progress, "processing", "tagging", processed, errors);
                                    }
                                    // Commit every `commit_every` successful writes in a single
                                    // transaction, then report progress.
                                    if pending.len() >= commit_every_usize {
                                        flush_tagging_batch(pool, &image_map, std::mem::take(&mut pending), merge_mode).await?;
                                    }
                                    if processed % commit_every == 0 {
                                        emit_progress(
                                            progress,
                                            "batch_committed",
                                            "tagging",
                                            processed,
                                            errors,
                                        );
                                    }
                                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                                        set.abort_all();
                                        log_info("Stop signal observed; aborting current tagging batch".to_string());
                                        break;
                                    }
                                    if let Some(design_id) = remaining.next() {
                                        spawn_tagging_task(
                                            &mut set,
                                            design_id,
                                            pool_arc.clone(),
                                            valid.clone(),
                                            synonyms.clone(),
                                            mode_options,
                                            gemini.clone(),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                // Flush any remaining suggestions (incl. on stop) so the tags
                // computed so far are committed before the next batch / run end.
                if !pending.is_empty() {
                    flush_tagging_batch(pool, &image_map, pending, merge_mode).await?;
                }
            }
        }
    }

    if let Some(stitching_action) = actions.stitching {
        if stitching_action.enabled.unwrap_or(true) {
            actions_run.push("stitching".to_string());

            let stitching_prior_count = count_stitching_tags(pool).await?;
            log_info(format!(
                "Stitching section: {} stitching tags existing before changes",
                stitching_prior_count
            ));

            let missing_previews_only = stitching_action.missing_previews_only.unwrap_or(false);
            let clear_mode = stitching_action
                .clear_stitching_mode
                .as_deref()
                .unwrap_or("none");
            if clear_mode == "unverified" || clear_mode == "all" {
                let cleared =
                    clear_stitching_tags(pool, clear_mode, missing_previews_only, include_archived)
                        .await?;
                let cleared_count = cleared.len();
                touched_design_ids.extend(cleared);
                let after_clear_count = count_stitching_tags(pool).await?;
                log_info(format!(
                    "After clear ({}): {} tags remaining, {} design ids cleared",
                    clear_mode, after_clear_count, cleared_count
                ));
            }
            let stitching_tag_lookup = get_stitching_tag_lookup(pool).await?;
            let valid_stitching_descriptions = stitching_tag_lookup
                .keys()
                .cloned()
                .collect::<HashSet<String>>();
            let default_stitching_tag_id = get_default_stitching_tag_id(pool).await?;
            // Page through matching designs in ascending-id batches of
            // `batch_size`, mirroring the fingerprint backfill.
            let mut stitching_cursor: i64 = 0;
            loop {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    break;
                }
                let stitching_candidates = select_stitching_candidates(
                    pool,
                    batch_size,
                    stitching_cursor,
                    missing_previews_only,
                    include_archived,
                )
                .await?;
                if stitching_candidates.is_empty() {
                    break;
                }
                if let Some(last) = stitching_candidates.last() {
                    stitching_cursor = last.id;
                }
                for candidate in stitching_candidates {
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break;
                    }
                    touched_design_ids.insert(candidate.id);
                    processed += 1;

                    let resolved_design_path = resolve_stored_design_path(&candidate.filepath);
                    let detected_descriptions =
                        stitch_identifier::suggest_stitching_from_pattern_file(
                            &resolved_design_path.to_string_lossy(),
                            &candidate.filename,
                            &candidate.filepath,
                            &valid_stitching_descriptions,
                            Some(0.70),
                        );

                    let mut detected_tag_ids = Vec::new();
                    for description in &detected_descriptions {
                        if let Some(tag_id) = stitching_tag_lookup.get(description) {
                            detected_tag_ids.push(*tag_id);
                        }
                    }

                    if detected_tag_ids.is_empty() {
                        if let Some(tag_id) = default_stitching_tag_id {
                            detected_tag_ids.push(tag_id);
                        }
                    }

                    if let Err(error) =
                        apply_stitching_tags(pool, candidate.id, &detected_tag_ids).await
                    {
                        errors += 1;
                        log_error(format!(
                            "Stitching update failed design_id={} error={}",
                            candidate.id, error
                        ));
                    }

                    emit_progress(progress, "processing", "stitching", processed, errors);
                    if processed % commit_every == 0 {
                        emit_progress(progress, "batch_committed", "stitching", processed, errors);
                    }
                }
            }

            let stitching_final_count = count_stitching_tags(pool).await?;
            log_info(format!(
                "Stitching section complete: {} stitching tags after processing",
                stitching_final_count
            ));
        }
    }

    if let Some(images_action) = actions.images {
        if images_action.enabled.unwrap_or(true) {
            actions_run.push("images".to_string());
            let mut image_cursor: i64 = 0;
            let mut pending_previews: Vec<PreviewBatchItem> = Vec::new();
            const PREVIEW_IMAGE_BATCH_SIZE: i64 = 500;
            const PREVIEW_IMAGE_COMMIT_EVERY: usize = 500;
            let image_batch_size = request
                .batch_size
                .map(|b| {
                    if b == 100 {
                        PREVIEW_IMAGE_BATCH_SIZE
                    } else {
                        b
                    }
                })
                .unwrap_or(PREVIEW_IMAGE_BATCH_SIZE)
                .max(1);
            let image_commit_every_usize = request
                .commit_every
                .map(|c| {
                    if c == 100 {
                        PREVIEW_IMAGE_COMMIT_EVERY
                    } else {
                        c.max(1) as usize
                    }
                })
                .unwrap_or(PREVIEW_IMAGE_COMMIT_EVERY)
                .max(1);
            let redo = images_action.redo.unwrap_or(false);

            loop {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    break;
                }
                let image_candidates = select_image_candidates(
                    pool,
                    redo,
                    image_batch_size,
                    image_cursor,
                    maintenance_scope.as_ref(),
                    include_archived,
                )
                .await?;
                if image_candidates.is_empty() {
                    break;
                }
                if let Some(last) = image_candidates.last() {
                    image_cursor = *last;
                }
                for design_id in image_candidates {
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break;
                    }
                    touched_design_ids.insert(design_id);
                    processed += 1;

                    match generate_preview_item(pool, design_id, redo).await {
                        Ok(Some(item)) => {
                            pending_previews.push(item);
                        }
                        Ok(None) => {}
                        Err(error) => {
                            errors += 1;
                            log_error(format!(
                                "Image action failed design_id={} error={}",
                                design_id, error
                            ));
                        }
                    }

                    emit_progress(progress, "processing", "images", processed, errors);

                    if pending_previews.len() >= image_commit_every_usize {
                        flush_preview_batch(pool, std::mem::take(&mut pending_previews)).await?;
                        emit_progress(progress, "batch_committed", "images", processed, errors);
                    }
                }
            }

            if !pending_previews.is_empty() {
                flush_preview_batch(pool, std::mem::take(&mut pending_previews)).await?;
                emit_progress(progress, "batch_committed", "images", processed, errors);
            }
        }
    }

    if let Some(color_counts_action) = actions.color_counts {
        if color_counts_action.enabled.unwrap_or(true) {
            actions_run.push("color_counts".to_string());
            let mut color_cursor: i64 = 0;
            loop {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    break;
                }
                let color_candidates = select_color_count_candidates(
                    pool,
                    batch_size,
                    color_cursor,
                    maintenance_scope.as_ref(),
                    color_counts_action.missing_previews_only.unwrap_or(false),
                    color_counts_action.overwrite.unwrap_or(false),
                    include_archived,
                )
                .await?;
                if color_candidates.is_empty() {
                    break;
                }
                if let Some(last) = color_candidates.last() {
                    color_cursor = *last;
                }
                for design_id in color_candidates {
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break;
                    }
                    touched_design_ids.insert(design_id);
                    processed += 1;
                    if let Err(error) = update_color_counts_only(pool, design_id).await {
                        errors += 1;
                        log_error(format!(
                            "Colour-count action failed design_id={} error={}",
                            design_id, error
                        ));
                    }

                    emit_progress(progress, "processing", "color_counts", processed, errors);
                    if processed % commit_every == 0 {
                        emit_progress(
                            progress,
                            "batch_committed",
                            "color_counts",
                            processed,
                            errors,
                        );
                    }
                }
            }
        }
    }

    if let Some(hoop_dimensions_action) = actions.hoop_dimensions {
        if hoop_dimensions_action.enabled.unwrap_or(true) {
            actions_run.push("hoop_dimensions".to_string());
            let mut hoop_cursor: i64 = 0;
            loop {
                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    break;
                }
                let hoop_candidates = select_hoop_dimension_candidates(
                    pool,
                    batch_size,
                    hoop_cursor,
                    maintenance_scope.as_ref(),
                    hoop_dimensions_action
                        .missing_previews_only
                        .unwrap_or(false),
                    hoop_dimensions_action.overwrite.unwrap_or(false),
                    include_archived,
                )
                .await?;
                if hoop_candidates.is_empty() {
                    break;
                }
                if let Some(last) = hoop_candidates.last() {
                    hoop_cursor = *last;
                }
                for design_id in hoop_candidates {
                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break;
                    }
                    touched_design_ids.insert(design_id);
                    processed += 1;
                    if let Err(error) = update_hoop_dimensions_only(pool, design_id).await {
                        errors += 1;
                        log_error(format!(
                            "Hoop/dimension action failed design_id={} error={}",
                            design_id, error
                        ));
                    }

                    emit_progress(progress, "processing", "hoop_dimensions", processed, errors);
                    if processed % commit_every == 0 {
                        emit_progress(
                            progress,
                            "batch_committed",
                            "hoop_dimensions",
                            processed,
                            errors,
                        );
                    }
                }
            }
        }
    }

    if let Some(fp_action) = actions.fingerprinting {
        if fp_action.enabled.unwrap_or(true) {
            actions_run.push("fingerprinting".to_string());
            let fp_summary =
                crate::services::fingerprint::run_fingerprint_backfill(pool, commit_every)
                    .await
                    .map_err(|e| AppError::database(format!("Fingerprint backfill failed: {e}")))?;
            processed += fp_summary.processed;
            errors += fp_summary.errors;
            if fp_summary.stopped {
                log_info("Fingerprint backfill stopped by user request".to_string());
            }
        }
    }

    if processed == 0 {
        processed = touched_design_ids.len() as i64;
    }

    let stopped = STOP_REQUESTED.load(Ordering::SeqCst);
    log_info(format!(
        "Run complete processed={} errors={} stopped={} actions={:?}",
        processed, errors, stopped, actions_run
    ));

    emit_progress(
        progress,
        if stopped { "stopped" } else { "completed" },
        "backfill",
        processed,
        errors,
    );

    let stitching_tag_count_after = count_stitching_tags(pool).await?;
    let image_tag_count_after = count_image_tags(pool).await?;
    let missing_preview_count_after = count_missing_previews(pool, include_archived).await?;

    Ok(UnifiedBackfillSummary {
        processed,
        errors,
        stopped,
        actions: actions_run,
        commit_every,
        batch_size,
        workers,
        stitching_tag_count_before,
        stitching_tag_count_after,
        image_tag_count_before,
        image_tag_count_after,
        missing_preview_count_before,
        missing_preview_count_after,
    })
}

pub async fn get_backfill_log_entries(
    _pool: &SqlitePool,
    limit: i64,
) -> Result<Vec<BackfillLogEntry>, String> {
    let bounded = limit.clamp(1, 200) as usize;
    let mut entries = Vec::new();

    entries.extend(read_log_tail(&info_log_path(), "info", bounded).map_err(|e| e.to_string())?);
    entries.extend(read_log_tail(&error_log_path(), "error", bounded).map_err(|e| e.to_string())?);

    if entries.len() > bounded {
        entries = entries[entries.len() - bounded..].to_vec();
    }

    Ok(entries)
}

fn normalize_tag_mode(raw: Option<&str>) -> &str {
    match raw
        .unwrap_or(TAG_ACTION_UNTAGGED)
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        TAG_ACTION_RETAG_ALL => TAG_ACTION_RETAG_ALL,
        TAG_ACTION_RETAG_ALL_UNVERIFIED => TAG_ACTION_RETAG_ALL_UNVERIFIED,
        TAG_ACTION_RETAG_VISION_NOT_ANALYZED => TAG_ACTION_RETAG_VISION_NOT_ANALYZED,
        TAG_ACTION_RETAG_VISION_NO_MATCH => TAG_ACTION_RETAG_VISION_NO_MATCH,
        TAG_ACTION_RETAG_VISION_ANALYZED => TAG_ACTION_RETAG_VISION_ANALYZED,
        _ => TAG_ACTION_UNTAGGED,
    }
}

fn normalize_merge_mode(raw: Option<&str>) -> &str {
    match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
        TAG_MERGE_ADD => TAG_MERGE_ADD,
        _ => TAG_MERGE_RESET,
    }
}

fn normalize_modes(raw: Option<&[String]>, has_api_key: bool) -> HashSet<String> {
    let mut modes = HashSet::new();
    modes.insert("path_rule".to_string());

    if let Some(values) = raw {
        for mode in values {
            let m = mode.trim().to_ascii_lowercase();
            if m == "path_rule" || (m == "ai_vision" && has_api_key) {
                modes.insert(m);
            }
        }
    }

    modes
}

async fn get_image_tag_lookup(pool: &SqlitePool) -> Result<HashMap<String, i64>, AppError> {
    let rows = sqlx::query(
		"SELECT id, description FROM tags WHERE lower(COALESCE(tag_group, '')) = 'image' ORDER BY description COLLATE NOCASE",
	)
	.fetch_all(pool)
	.await
	.map_err(|e| AppError::database(format!("failed to load image tag lookup: {e}")))?;

    let mut map = HashMap::new();
    for row in rows {
        let tag_id: i64 = row
            .try_get("id")
            .map_err(|e| AppError::database(format!("failed to read tag id: {e}")))?;
        let description: String = row
            .try_get("description")
            .map_err(|e| AppError::database(format!("failed to read tag description: {e}")))?;
        map.insert(description, tag_id);
    }

    Ok(map)
}

/// Returns the `FROM designs ... WHERE ...` SQL fragment for the given tagging
/// action. Shared by the candidate pager ([`select_tagging_design_ids`]) and the
/// candidate counter ([`count_tagging_candidates`]) so the pre-flight count
/// always matches exactly what a run will touch.
fn tagging_scope_from_where(mode: &str) -> &'static str {
    match mode {
        TAG_ACTION_RETAG_ALL => "FROM designs d WHERE 1 = 1",
        TAG_ACTION_RETAG_ALL_UNVERIFIED => {
            "FROM designs d WHERE COALESCE(d.image_tags_verified, 0) = 0"
        }
        TAG_ACTION_RETAG_VISION_NOT_ANALYZED => {
            "FROM designs d WHERE COALESCE(d.vision_ai_analyzed, 0) = 0"
        }
        TAG_ACTION_RETAG_VISION_NO_MATCH => {
            "FROM designs d WHERE COALESCE(d.vision_ai_analyzed, 0) = 1 AND COALESCE(d.vision_ai_matched, 0) = 0"
        }
        TAG_ACTION_RETAG_VISION_ANALYZED => {
            "FROM designs d WHERE COALESCE(d.vision_ai_analyzed, 0) = 1"
        }
        _ => "FROM designs d
\t\t WHERE NOT EXISTS (
\t\t   SELECT 1
\t\t   FROM design_tags dt
\t\t   JOIN tags t ON t.id = dt.tag_id
\t\t   WHERE dt.design_id = d.id AND lower(COALESCE(t.tag_group, '')) = 'image'
\t\t )",
    }
}

pub(crate) fn is_path_under_root(candidate: &str, root: &Path) -> bool {
    crate::paths::path_within(Path::new(candidate), root)
}

/// A validated folder scope for a tagging run.
#[derive(Debug, Clone)]
pub(crate) struct TaggingFolderScope {
    /// Folder path relative to the library root (`""` for the root itself).
    pub rel: String,
    /// Whether the selected folder is the library root.
    pub is_root: bool,
}

/// The candidate scope of an enabled tagging action, captured so maintenance
/// actions (`images`, `color_counts`, `hoop_dimensions`) that run in the SAME
/// request are bounded to the exact same designs the tagging action would touch
/// (its mode + folder union + verified exclusion). When no tagging action is
/// enabled there is no `ScopedRun` and maintenance actions process the whole
/// catalogue.
#[derive(Debug, Clone)]
pub(crate) struct ScopedRun {
    /// Normalized tagging action (`tag_untagged`, `retag_all`, …).
    pub mode: String,
    /// Validated folder scopes bounding the run (empty = whole library).
    pub folder_scopes: Vec<TaggingFolderScope>,
    pub include_subfolders: bool,
    pub exclude_verified: bool,
    pub include_archived: bool,
}

/// Validate and resolve an optional absolute `folder_path` into a folder scope
/// bounded to `root`. Returns `Ok(None)` when no folder was requested; rejects
/// paths that do not exist, are not directories, or fall outside the root.
pub(crate) fn resolve_folder_scope_under(
    folder_path: Option<&str>,
    root: &Path,
) -> Result<Option<TaggingFolderScope>, AppError> {
    let Some(raw) = folder_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };

    let candidate = Path::new(raw);
    if !candidate.exists() {
        return Err(AppError::invalid_input(format!(
            "Folder does not exist: {raw}"
        )));
    }
    if !candidate.is_dir() {
        return Err(AppError::invalid_input(format!(
            "Selected path is not a folder: {raw}"
        )));
    }
    if !is_path_under_root(raw, root) {
        return Err(AppError::invalid_input(format!(
            "Folder is outside the Data Storage Location ({})",
            root.to_string_lossy()
        )));
    }

    let rel = crate::paths::relative_path_under_root(raw, root);
    let is_root = rel.is_empty();
    Ok(Some(TaggingFolderScope { rel, is_root }))
}

/// Validate and resolve a list of absolute `folder_paths` (each bounded to the
/// designs library root resolved from the app paths) into a list of folder
/// scopes. An empty input yields an empty list (no folder filter). Any invalid,
/// non-directory, or out-of-bounds path aborts with an error. When both a
/// `folder_paths` list and a legacy single `folder_path` are present, the list
/// wins; otherwise the single path is folded into a one-element list.
pub(crate) fn resolve_folder_scopes_from_options(
    folder_paths: Option<&[String]>,
    folder_path: Option<&str>,
) -> Result<Vec<TaggingFolderScope>, AppError> {
    let root = crate::paths::resolve_app_paths()
        .map(|p| p.embroidery_designs_dir)
        .unwrap_or_else(|_| PathBuf::from("MachineEmbroideryDesigns"));

    let sources: Vec<&str> = match folder_paths {
        Some(list) => list.iter().map(String::as_str).collect(),
        None => match folder_path.map(str::trim).filter(|s| !s.is_empty()) {
            Some(single) => vec![single],
            None => Vec::new(),
        },
    };

    let mut scopes = Vec::with_capacity(sources.len());
    for raw in sources {
        let Some(scope) = resolve_folder_scope_under(Some(raw), &root)? else {
            continue;
        };
        scopes.push(scope);
    }
    Ok(scopes)
}

/// Escape LIKE wildcards so folder names containing `%` / `_` match literally.
fn like_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// Append an `AND (...)` group restricting `d.filepath` to designs under ANY of
/// the given folder scopes (a distinct union).
///
/// Stored filepaths are canonical library-relative paths (`Flowers/rose.pes`),
/// so a single predictable `LIKE` over each scope prefix suffices (no multi-form
/// `OR` of absolute / bare / prefix forms). With `include_subfolders` false,
/// designs deeper than one level are excluded; designs directly at the library
/// root (no `/`) are handled separately. When one of the scopes is the library
/// root AND subfolders are included, the whole library is in scope and no folder
/// filter is emitted.
fn push_folder_scopes_clauses(
    query: &mut QueryBuilder<Sqlite>,
    scopes: &[TaggingFolderScope],
    include_subfolders: bool,
) {
    if scopes.is_empty() {
        return;
    }
    // Root selection with subfolders means the entire library is in scope.
    if include_subfolders && scopes.iter().any(|s| s.is_root) {
        return;
    }

    query.push(" AND ( ");
    let mut first = true;
    for scope in scopes {
        if !first {
            query.push(" OR ");
        }
        first = false;
        query.push("( ");
        if scope.is_root {
            // Only reachable when include_subfolders is false: root-level
            // designs have no '/' at all.
            query.push(" d.filepath NOT LIKE '%/%' ");
        } else {
            // Canonical form: '<rel>/<file>', or '<rel>/<sub>/.../<file>'.
            let prefix = format!("{}/", like_escape(&scope.rel));
            query.push(" d.filepath LIKE ");
            query.push_bind(format!("{prefix}%"));
            query.push(" ESCAPE '\\' ");
            if !include_subfolders {
                // Immediate children only: one segment after '<rel>/'.
                query.push(" AND d.filepath NOT LIKE ");
                query.push_bind(format!("{prefix}%/%"));
                query.push(" ESCAPE '\\' ");
            }
        }
        query.push(" )");
    }
    query.push(" ) ");
}

/// Append `AND d.id IN (SELECT d.id FROM designs d WHERE …)` restricting a
/// maintenance candidate query to the designs a tagging action with `scope.mode`
/// would process, including its folder union and (optionally) verified exclusion.
/// When `scope` is `None` nothing is appended and the query stays over the whole
/// catalogue. Requires the outer query to use the `d` alias.
fn push_tagging_scope_filter(query: &mut QueryBuilder<Sqlite>, scope: Option<&ScopedRun>) {
    let Some(scope) = scope else {
        return;
    };
    query.push(" AND d.id IN (SELECT d.id ");
    query.push(tagging_scope_from_where(&scope.mode));
    push_folder_scopes_clauses(query, &scope.folder_scopes, scope.include_subfolders);
    if scope.exclude_verified {
        query.push(" AND COALESCE(d.image_tags_verified, 0) = 0");
    }
    if !scope.include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    query.push(") ");
}

/// A `COUNT(*)` over the shared scope fragment with an optional verified filter
/// and optional folder scope, so the total/unverified/verified breakdown stays
/// aligned with the pager.
async fn count_scope_with_filter(
    pool: &SqlitePool,
    base: &str,
    folder_scopes: &[TaggingFolderScope],
    include_subfolders: bool,
    include_archived: bool,
    verified_filter: &str,
) -> Result<i64, AppError> {
    let mut query = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) ");
    query.push(base);
    push_folder_scopes_clauses(&mut query, folder_scopes, include_subfolders);
    if !include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    query.push(verified_filter);
    query
        .build_query_scalar::<i64>()
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to count tagging candidates: {e}")))
}

/// Total / unverified / verified candidate counts for a tagging scope, all built
/// from the exact same scope predicate as [`select_tagging_design_ids`] so the
/// pre-flight breakdown always matches what a run will touch.
#[derive(Debug, Clone, Serialize)]
pub struct TaggingScopeCounts {
    pub total_count: i64,
    pub unverified_count: i64,
    pub verified_count: i64,
}

/// Count the designs a tagging run with the given `action` would process, split
/// into total, unverified and verified. The UI uses `unverified_count` when
/// "exclude human-verified designs" is enabled and `total_count` otherwise.
pub(crate) async fn count_tagging_candidates(
    pool: &SqlitePool,
    action: &str,
    folder_scopes: &[TaggingFolderScope],
    include_subfolders: bool,
    include_archived: bool,
) -> Result<TaggingScopeCounts, AppError> {
    let base = tagging_scope_from_where(normalize_tag_mode(Some(action)));
    let total = count_scope_with_filter(
        pool,
        base,
        folder_scopes,
        include_subfolders,
        include_archived,
        "",
    )
    .await?;
    let unverified = count_scope_with_filter(
        pool,
        base,
        folder_scopes,
        include_subfolders,
        include_archived,
        " AND COALESCE(d.image_tags_verified, 0) = 0",
    )
    .await?;
    let verified = count_scope_with_filter(
        pool,
        base,
        folder_scopes,
        include_subfolders,
        include_archived,
        " AND COALESCE(d.image_tags_verified, 0) = 1",
    )
    .await?;
    Ok(TaggingScopeCounts {
        total_count: total,
        unverified_count: unverified,
        verified_count: verified,
    })
}

async fn select_tagging_design_ids(
    pool: &SqlitePool,
    mode: &str,
    limit: i64,
    min_id: i64,
    exclude_verified: bool,
    folder_scopes: &[TaggingFolderScope],
    include_subfolders: bool,
    include_archived: bool,
) -> Result<Vec<i64>, AppError> {
    // `min_id` is a keyset cursor so the caller can page through ALL matching
    // designs in ascending-id batches (see the pagination loop in
    // `run_unified_backfill`). Without it, an "ALL" mode such as `retag_all`
    // re-selects the same first `limit` rows on every run.
    let mut query = QueryBuilder::<Sqlite>::new("SELECT d.id ");
    query.push(tagging_scope_from_where(mode));
    push_folder_scopes_clauses(&mut query, folder_scopes, include_subfolders);
    if exclude_verified {
        query.push(" AND COALESCE(d.image_tags_verified, 0) = 0");
    }
    if !include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    query.push(" AND d.id > ");
    query.push_bind(min_id);
    query.push(" ORDER BY d.id ASC LIMIT ");
    query.push_bind(limit);

    let rows = query
        .build_query_scalar::<i64>()
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to select tagging design ids: {e}")))?;

    let mut ids = Vec::with_capacity(rows.len());
    for id in rows {
        ids.push(id);
    }
    Ok(ids)
}

/// Output of a single compute-only tagging worker task: the design id plus the
/// computed [`TagComputeResult`] (merged descriptions + per-mode AI flags), or
/// `Err` on failure.
type TaggingWorkerOutput = (i64, Result<TagComputeResult, AppError>);

/// Spawn a single concurrent tagging task for `design_id`. Workers only COMPUTE
/// the result (a read-only operation — no DB writes); the caller applies the
/// returned result later in a batched transaction. Shared read-only data (valid
/// descriptions) and the connection pool are passed via cheap `Arc` clones so each
/// worker can run independently.
fn spawn_tagging_task(
    set: &mut JoinSet<TaggingWorkerOutput>,
    design_id: i64,
    pool: Arc<SqlitePool>,
    valid_descriptions: Arc<HashSet<String>>,
    synonyms: Arc<HashMap<String, Vec<String>>>,
    mode_options: TaggingModeOptions,
    gemini: Option<Arc<GeminiClient>>,
) {
    set.spawn(async move {
        let result = compute_design_tagging(
            &pool,
            design_id,
            &valid_descriptions,
            &synonyms,
            &mode_options,
            gemini.as_deref(),
        )
        .await;
        (design_id, result)
    });
}

/// Compute the tagging result for a single design WITHOUT writing to the
/// database. Returns the merged descriptions + per-mode AI outcome flags. The
/// caller applies the result later in a batched transaction (see the tagging
/// loop), so a run can commit thousands of designs' writes in a handful of
/// transactions.
async fn compute_design_tagging(
    pool: &SqlitePool,
    design_id: i64,
    valid_descriptions: &HashSet<String>,
    synonyms: &HashMap<String, Vec<String>>,
    mode_options: &TaggingModeOptions,
    gemini: Option<&GeminiClient>,
) -> Result<TagComputeResult, AppError> {
    // Only fetch the preview image when Gemini Vision is enabled, so large
    // BLOBs aren't read for every design in a File & Folder Rules-only run.
    let select_sql = if mode_options.visual_ai_enabled {
        "SELECT filename, filepath, image_data FROM designs WHERE id = ?"
    } else {
        "SELECT filename, filepath FROM designs WHERE id = ?"
    };
    let row = sqlx::query(select_sql)
        .bind(design_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to read design row for tagging: {e}")))?;

    let Some(row) = row else {
        return Ok(TagComputeResult::default());
    };

    let filename: String = row
        .try_get("filename")
        .map_err(|e| AppError::database(format!("failed to read filename: {e}")))?;
    let filepath: String = row
        .try_get("filepath")
        .map_err(|e| AppError::database(format!("failed to read filepath: {e}")))?;
    let image_data: Option<Vec<u8>> = if mode_options.visual_ai_enabled {
        row.try_get("image_data")
            .map_err(|e| AppError::database(format!("failed to read image data: {e}")))?
    } else {
        None
    };

    let (source_id, designer_id) = match sqlx::query_as::<_, (Option<i64>, Option<i64>)>(
        "SELECT source_id, designer_id FROM designs WHERE id = ?",
    )
    .bind(design_id)
    .fetch_optional(pool)
    .await
    {
        Ok(Some(ids)) => ids,
        _ => (None, None),
    };

    let mut excluded_names: Vec<String> = Vec::new();
    if let Some(src_id) = source_id {
        if let Ok(Some(name)) =
            sqlx::query_scalar::<_, String>("SELECT name FROM sources WHERE id = ?")
                .bind(src_id)
                .fetch_optional(pool)
                .await
        {
            excluded_names.push(name);
        }
    }
    if let Some(des_id) = designer_id {
        if let Ok(Some(name)) =
            sqlx::query_scalar::<_, String>("SELECT name FROM designers WHERE id = ?")
                .bind(des_id)
                .fetch_optional(pool)
                .await
        {
            excluded_names.push(name);
        }
    }
    let excluded_refs: Vec<&str> = excluded_names.iter().map(|s| s.as_str()).collect();

    crate::services::auto_tagging::compute_tags_for_input_with_exclusions(
        &filename,
        &filepath,
        image_data.as_deref(),
        valid_descriptions,
        synonyms,
        mode_options,
        gemini,
        &excluded_refs,
    )
    .await
}

#[cfg(test)]
fn suggest_visual_ai_descriptions(
    filename: &str,
    filepath: &str,
    valid_descriptions: &HashSet<String>,
) -> Vec<String> {
    crate::services::auto_tagging::suggest_visual_ai_descriptions(
        filename,
        filepath,
        valid_descriptions,
    )
}

/// Apply a set of computed tagging suggestions in a single SQLite transaction.
/// This is the actual commit batching: `commit_every` designs' writes share one
/// transaction (one journal + fsync) instead of one autocommit per statement.
async fn flush_tagging_batch(
    pool: &SqlitePool,
    image_tag_map: &HashMap<String, i64>,
    results: Vec<TagBatchEntry>,
    merge_mode: &str,
) -> Result<(), AppError> {
    crate::services::auto_tagging::apply_tagging_batch(pool, image_tag_map, results, merge_mode)
        .await
}

async fn count_stitching_tags(pool: &SqlitePool) -> Result<i64, AppError> {
    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*)
		 FROM design_tags dt
		 JOIN tags t ON t.id = dt.tag_id
		 WHERE lower(COALESCE(t.tag_group, '')) = 'stitching'",
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to count stitching tags: {e}")))?;
    Ok(count)
}

async fn count_image_tags(pool: &SqlitePool) -> Result<i64, AppError> {
    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*)
		 FROM design_tags dt
		 JOIN tags t ON t.id = dt.tag_id
		 WHERE lower(COALESCE(t.tag_group, '')) = 'image'",
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to count image tags: {e}")))?;
    Ok(count)
}

/// Number of designs that have no stored preview (`image_data IS NULL`) — the flagged
/// "needs attention" set whose preview could not be generated.
pub(crate) async fn count_missing_previews(
    pool: &SqlitePool,
    include_archived: bool,
) -> Result<i64, AppError> {
    let sql = if include_archived {
        "SELECT COUNT(*) FROM designs WHERE image_data IS NULL"
    } else {
        "SELECT COUNT(*) FROM designs WHERE image_data IS NULL AND COALESCE(is_archived, 0) = 0"
    };
    let count = sqlx::query_scalar::<_, i64>(sql)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to count missing previews: {e}")))?;
    Ok(count)
}
pub(crate) async fn clear_stitching_tags(
    pool: &SqlitePool,
    mode: &str,
    missing_previews_only: bool,
    include_archived: bool,
) -> Result<Vec<i64>, AppError> {
    let mut select_query = QueryBuilder::<Sqlite>::new(
        "SELECT DISTINCT dt.design_id AS id
         FROM design_tags dt
         JOIN designs d ON d.id = dt.design_id
         JOIN tags t ON t.id = dt.tag_id
         WHERE lower(COALESCE(t.tag_group, '')) = 'stitching'",
    );
    if mode != "all" {
        select_query.push(" AND COALESCE(d.stitching_tags_verified, 0) = 0");
    }
    if missing_previews_only {
        select_query.push(" AND d.image_data IS NULL");
    }
    if !include_archived {
        select_query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }

    let rows =
        select_query.build().fetch_all(pool).await.map_err(|e| {
            AppError::database(format!("failed to load stitching tag candidates: {e}"))
        })?;

    let mut delete_query = QueryBuilder::<Sqlite>::new(
        "DELETE FROM design_tags
         WHERE design_id IN (SELECT d.id FROM designs d WHERE 1 = 1",
    );
    if mode != "all" {
        delete_query.push(" AND COALESCE(d.stitching_tags_verified, 0) = 0");
    }
    if missing_previews_only {
        delete_query.push(" AND d.image_data IS NULL");
    }
    if !include_archived {
        delete_query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    delete_query.push(
        ") AND tag_id IN (SELECT id FROM tags WHERE lower(COALESCE(tag_group, '')) = 'stitching')",
    );

    delete_query
        .build()
        .execute(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to clear stitching tags: {e}")))?;

    let mut ids = Vec::new();
    for row in rows {
        ids.push(
            row.try_get::<i64, _>("id").map_err(|e| {
                AppError::database(format!("failed to read stitching-design id: {e}"))
            })?,
        );
    }

    if mode == "all" {
        let mut reset_query = QueryBuilder::<Sqlite>::new(
            "UPDATE designs SET stitching_tags_verified = 0 WHERE stitching_tags_verified = 1",
        );
        if missing_previews_only {
            reset_query.push(" AND image_data IS NULL");
        }
        if !include_archived {
            reset_query.push(" AND COALESCE(is_archived, 0) = 0");
        }
        reset_query.build().execute(pool).await.map_err(|e| {
            AppError::database(format!("failed to reset stitching_tags_verified: {e}"))
        })?;
    }

    Ok(ids)
}

pub(crate) async fn select_stitching_candidates(
    pool: &SqlitePool,
    limit: i64,
    min_id: i64,
    missing_previews_only: bool,
    include_archived: bool,
) -> Result<Vec<StitchingCandidate>, AppError> {
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT d.id, d.filename, d.filepath
         FROM designs d
         WHERE NOT EXISTS (
           SELECT 1
           FROM design_tags dt
           JOIN tags t ON t.id = dt.tag_id
           WHERE dt.design_id = d.id AND lower(COALESCE(t.tag_group, '')) = 'stitching'
         )",
    );
    if missing_previews_only {
        query.push(" AND d.image_data IS NULL");
    }
    if !include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    query.push(" AND d.id > ");
    query.push_bind(min_id);
    query.push(" ORDER BY d.id ASC LIMIT ");
    query.push_bind(limit);

    let rows =
        query.build().fetch_all(pool).await.map_err(|e| {
            AppError::database(format!("failed to select stitching candidates: {e}"))
        })?;

    let mut candidates = Vec::new();
    for row in rows {
        candidates.push(StitchingCandidate {
            id: row.try_get::<i64, _>("id").map_err(|e| {
                AppError::database(format!("failed to read stitching candidate id: {e}"))
            })?,
            filename: row.try_get::<String, _>("filename").map_err(|e| {
                AppError::database(format!("failed to read stitching filename: {e}"))
            })?,
            filepath: row.try_get::<String, _>("filepath").map_err(|e| {
                AppError::database(format!("failed to read stitching filepath: {e}"))
            })?,
        });
    }
    Ok(candidates)
}

#[derive(Debug, Clone)]
pub(crate) struct StitchingCandidate {
    id: i64,
    filename: String,
    filepath: String,
}

async fn get_stitching_tag_lookup(pool: &SqlitePool) -> Result<HashMap<String, i64>, AppError> {
    let rows = sqlx::query(
        "SELECT id, description
		 FROM tags
		 WHERE lower(COALESCE(tag_group, '')) = 'stitching'",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to load stitching tag lookup: {e}")))?;

    let mut map = HashMap::new();
    for row in rows {
        let tag_id = row
            .try_get::<i64, _>("id")
            .map_err(|e| AppError::database(format!("failed to read stitching tag id: {e}")))?;
        let description = row.try_get::<String, _>("description").map_err(|e| {
            AppError::database(format!("failed to read stitching tag description: {e}"))
        })?;
        map.insert(description, tag_id);
    }
    Ok(map)
}

async fn get_default_stitching_tag_id(pool: &SqlitePool) -> Result<Option<i64>, AppError> {
    let row = sqlx::query(
		"SELECT id
		 FROM tags
		 WHERE lower(COALESCE(tag_group, '')) = 'stitching'
		 ORDER BY CASE WHEN lower(description) = 'line outline' THEN 0 ELSE 1 END, description COLLATE NOCASE
		 LIMIT 1",
	)
	.fetch_optional(pool)
	.await
	.map_err(|e| AppError::database(format!("failed to read default stitching tag id: {e}")))?;

    Ok(row.and_then(|record| record.try_get::<i64, _>("id").ok()))
}

async fn apply_stitching_tags(
    pool: &SqlitePool,
    design_id: i64,
    tag_ids: &[i64],
) -> Result<(), AppError> {
    let existing_rows: Vec<i64> = sqlx::query_scalar(
        "SELECT dt.tag_id \
         FROM design_tags dt \
         INNER JOIN tags t ON t.id = dt.tag_id \
         WHERE dt.design_id = ? \
           AND lower(COALESCE(t.tag_group, '')) = 'stitching'",
    )
    .bind(design_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to fetch existing stitching tags: {e}")))?;

    let existing_set: std::collections::HashSet<i64> = existing_rows.into_iter().collect();
    let target_set: std::collections::HashSet<i64> = tag_ids.iter().copied().collect();
    let tags_changed = existing_set != target_set;

    sqlx::query(
        "DELETE FROM design_tags
		 WHERE design_id = ?
		   AND tag_id IN (SELECT id FROM tags WHERE lower(COALESCE(tag_group, '')) = 'stitching')",
    )
    .bind(design_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to clear unverified stitching tags: {e}")))?;

    for tag_id in tag_ids {
        sqlx::query("INSERT OR IGNORE INTO design_tags (design_id, tag_id) VALUES (?, ?)")
            .bind(design_id)
            .bind(*tag_id)
            .execute(pool)
            .await
            .map_err(|e| AppError::database(format!("failed to insert stitching tag: {e}")))?;
    }

    if tags_changed {
        sqlx::query(
            "UPDATE designs SET stitching_tags_verified = 0, date_updated = datetime('now') WHERE id = ?",
        )
        .bind(design_id)
        .execute(pool)
        .await
        .map_err(|e| {
            AppError::database(format!(
                "failed to update stitching verification and date_updated: {e}"
            ))
        })?;
    } else {
        sqlx::query("UPDATE designs SET stitching_tags_verified = 0 WHERE id = ?")
            .bind(design_id)
            .execute(pool)
            .await
            .map_err(|e| {
                AppError::database(format!("failed to update stitching verification: {e}"))
            })?;
    }

    Ok(())
}

async fn select_image_candidates(
    pool: &SqlitePool,
    redo: bool,
    limit: i64,
    min_id: i64,
    scope: Option<&ScopedRun>,
    include_archived: bool,
) -> Result<Vec<i64>, AppError> {
    // When redo is false, only designs with no stored preview are candidates.
    // `scope` optionally bounds the whole query to an accompanying tagging action's
    // candidate set (folder union / untagged / vision scopes).
    let mut query = QueryBuilder::<Sqlite>::new("SELECT d.id FROM designs d WHERE 1 = 1");
    if !redo {
        query.push(" AND image_data IS NULL");
    }
    if !include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    push_tagging_scope_filter(&mut query, scope);
    query.push(" AND d.id > ");
    query.push_bind(min_id);
    query.push(" ORDER BY d.id ASC LIMIT ");
    query.push_bind(limit);

    let rows = query
        .build_query_scalar::<i64>()
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to select image candidates: {e}")))?;

    Ok(rows)
}

#[derive(Debug)]
struct PreviewBatchItem {
    design_id: i64,
    image_data: Option<Vec<u8>>,
    image_type: Option<String>,
    width_mm: Option<i64>,
    height_mm: Option<i64>,
    preview_error: Option<String>,
}

async fn generate_preview_item(
    pool: &SqlitePool,
    design_id: i64,
    _redo: bool,
) -> Result<Option<PreviewBatchItem>, AppError> {
    let row = sqlx::query("SELECT filepath FROM designs WHERE id = ?")
        .bind(design_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to read filepath for preview: {e}")))?;

    let Some(row) = row else {
        return Ok(None);
    };

    let filepath: String = row
        .try_get("filepath")
        .map_err(|e| AppError::database(format!("failed to read filepath: {e}")))?;
    let resolved_path = resolve_stored_design_path(&filepath);
    let outcome = design_metadata::parse_design_file_lenient(&resolved_path);
    let preview_error = if outcome.parsed.image_data.is_none() {
        outcome.error.as_ref().map(|err| {
            if err.contains("design_exceeds_hoop") {
                "design_exceeds_hoop".to_string()
            } else {
                "unreadable".to_string()
            }
        })
    } else {
        None
    };

    Ok(Some(PreviewBatchItem {
        design_id,
        image_data: outcome.parsed.image_data,
        image_type: outcome.parsed.image_type,
        width_mm: outcome.parsed.width_mm,
        height_mm: outcome.parsed.height_mm,
        preview_error,
    }))
}

async fn flush_preview_batch(
    pool: &SqlitePool,
    batch: Vec<PreviewBatchItem>,
) -> Result<(), AppError> {
    if batch.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await.map_err(|e| {
        AppError::database(format!("failed to start preview batch transaction: {e}"))
    })?;

    for item in batch {
        sqlx::query(
            "UPDATE designs
			 SET image_data = ?,
			     image_type = ?,
			     width_mm = ?,
			     height_mm = ?,
			     preview_error = ?
			 WHERE id = ?",
        )
        .bind(item.image_data)
        .bind(item.image_type)
        .bind(item.width_mm)
        .bind(item.height_mm)
        .bind(item.preview_error)
        .bind(item.design_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::database(format!("failed to store preview in batch: {e}")))?;
    }

    tx.commit().await.map_err(|e| {
        AppError::database(format!("failed to commit preview batch transaction: {e}"))
    })?;

    Ok(())
}

/// Convert a stored DB filepath into an absolute on-disk path under the
/// resolved designs library root. Delegates to the shared single source of
/// truth, which handles the canonical library-relative form
/// (`Flowers/rose.pes`), legacy `/MachineEmbroideryDesigns/…` forms, bare
/// relative paths, and truly absolute paths (returned as-is).
fn resolve_stored_design_path(stored_filepath: &str) -> PathBuf {
    let designs_base = crate::paths::resolve_app_paths()
        .map(|paths| paths.embroidery_designs_dir)
        .unwrap_or_else(|_| PathBuf::from("MachineEmbroideryDesigns"));
    crate::paths::resolve_design_filepath(stored_filepath, &designs_base)
}

async fn select_color_count_candidates(
    pool: &SqlitePool,
    limit: i64,
    min_id: i64,
    scope: Option<&ScopedRun>,
    missing_previews_only: bool,
    overwrite: bool,
    include_archived: bool,
) -> Result<Vec<i64>, AppError> {
    let mut query = QueryBuilder::<Sqlite>::new(if overwrite {
        // Recompute & overwrite every row in the population (no NULL gap filter).
        "SELECT d.id FROM designs d WHERE 1 = 1"
    } else {
        "SELECT d.id FROM designs d WHERE 1 = 1 AND (d.stitch_count IS NULL OR d.color_count IS NULL OR d.color_change_count IS NULL)"
    });
    if missing_previews_only {
        query.push(" AND d.image_data IS NULL");
    }
    if !include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    push_tagging_scope_filter(&mut query, scope);
    query.push(" AND d.id > ");
    query.push_bind(min_id);
    query.push(" ORDER BY d.id ASC LIMIT ");
    query.push_bind(limit);

    let rows = query
        .build_query_scalar::<i64>()
        .fetch_all(pool)
        .await
        .map_err(|e| {
            AppError::database(format!("failed to select colour-count candidates: {e}"))
        })?;

    Ok(rows)
}

async fn update_color_counts_only(pool: &SqlitePool, design_id: i64) -> Result<(), AppError> {
    let row = sqlx::query("SELECT filepath FROM designs WHERE id = ?")
        .bind(design_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| {
            AppError::database(format!("failed to read filepath for color counts: {e}"))
        })?;

    let Some(row) = row else {
        return Ok(());
    };

    let filepath: String = row
        .try_get("filepath")
        .map_err(|e| AppError::database(format!("failed to read filepath: {e}")))?;
    let resolved_path = resolve_stored_design_path(&filepath);
    let result =
        design_metadata::parse_design_file(&resolved_path).map_err(AppError::invalid_input)?;

    sqlx::query(
        "UPDATE designs
		 SET stitch_count = COALESCE(?, stitch_count),
		     color_count = COALESCE(?, color_count),
		     color_change_count = COALESCE(?, color_change_count)
		 WHERE id = ?",
    )
    .bind(result.stitch_count)
    .bind(result.color_count)
    .bind(result.color_change_count)
    .bind(design_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to update color counts: {e}")))?;

    Ok(())
}

async fn get_i64_setting(pool: &SqlitePool, key: &str) -> Result<Option<i64>, AppError> {
    let value = sqlx::query("SELECT value FROM settings WHERE key = ? LIMIT 1")
        .bind(key)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to read integer setting {key}: {e}")))?
        .and_then(|row| row.try_get::<String, _>("value").ok());

    Ok(value.and_then(|raw| raw.trim().parse::<i64>().ok()))
}

async fn get_string_setting(pool: &SqlitePool, key: &str) -> Result<Option<String>, AppError> {
    let value = sqlx::query("SELECT value FROM settings WHERE key = ? LIMIT 1")
        .bind(key)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to read string setting {key}: {e}")))?
        .and_then(|row| row.try_get::<String, _>("value").ok());

    Ok(value)
}

/// Build the message shown when a Gemini run aborts on a rate-limit (429).
/// On the free tier we stop hard (no retry) and tell the user roughly how long
/// to wait, using the API's `Retry-After` seconds when available. On paid tier
/// we keep the existing guidance (raise delay / lower workers).
fn free_tier_rate_limit_message(error: &AppError, free_tier: bool) -> String {
    crate::services::auto_tagging::rate_limit_message(error, free_tier)
}

fn default_workers_for(free_tier: bool) -> i64 {
    crate::services::auto_tagging::default_workers_for(free_tier)
}

fn default_delay_for(free_tier: bool) -> f64 {
    crate::services::auto_tagging::default_delay_for(free_tier)
}

async fn select_hoop_dimension_candidates(
    pool: &SqlitePool,
    limit: i64,
    min_id: i64,
    scope: Option<&ScopedRun>,
    missing_previews_only: bool,
    overwrite: bool,
    include_archived: bool,
) -> Result<Vec<i64>, AppError> {
    let mut query = QueryBuilder::<Sqlite>::new(if overwrite {
        // Recompute & overwrite every row in the population (no NULL gap filter).
        "SELECT d.id FROM designs d WHERE 1 = 1"
    } else {
        "SELECT d.id FROM designs d WHERE 1 = 1 AND (d.width_mm IS NULL OR d.height_mm IS NULL OR d.hoop_id IS NULL)"
    });
    if missing_previews_only {
        query.push(" AND d.image_data IS NULL");
    }
    if !include_archived {
        query.push(" AND COALESCE(d.is_archived, 0) = 0");
    }
    push_tagging_scope_filter(&mut query, scope);
    query.push(" AND d.id > ");
    query.push_bind(min_id);
    query.push(" ORDER BY d.id ASC LIMIT ");
    query.push_bind(limit);

    let rows = query
        .build_query_scalar::<i64>()
        .fetch_all(pool)
        .await
        .map_err(|e| {
            AppError::database(format!("failed to select hoop dimension candidates: {e}"))
        })?;

    Ok(rows)
}

async fn update_hoop_dimensions_only(pool: &SqlitePool, design_id: i64) -> Result<(), AppError> {
    let row = sqlx::query("SELECT filepath FROM designs WHERE id = ?")
        .bind(design_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| {
            AppError::database(format!("failed to read filepath for hoop dimensions: {e}"))
        })?;

    let Some(row) = row else {
        return Ok(());
    };

    let filepath: String = row
        .try_get("filepath")
        .map_err(|e| AppError::database(format!("failed to read filepath: {e}")))?;
    let resolved_path = resolve_stored_design_path(&filepath);
    let parsed =
        design_metadata::parse_design_file(&resolved_path).map_err(AppError::invalid_input)?;

    let hoop_id =
        design_metadata::recommend_hoop_for_design(pool, parsed.width_mm, parsed.height_mm)
            .await
            .map_err(AppError::database)?;

    sqlx::query(
        "UPDATE designs
\t\t SET width_mm = ?,
\t\t     height_mm = ?,
\t\t     hoop_id = ?
\t\t WHERE id = ?",
    )
    .bind(parsed.width_mm)
    .bind(parsed.height_mm)
    .bind(hoop_id)
    .bind(design_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::database(format!("failed to update hoop dimensions: {e}")))?;

    Ok(())
}

async fn get_f64_setting(pool: &SqlitePool, key: &str) -> Result<Option<f64>, AppError> {
    let value = sqlx::query("SELECT value FROM settings WHERE key = ? LIMIT 1")
        .bind(key)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::database(format!("failed to read float setting {key}: {e}")))?
        .and_then(|row| row.try_get::<String, _>("value").ok());

    Ok(value.and_then(|raw| raw.trim().parse::<f64>().ok()))
}

fn resolve_i64_option(
    request: Option<i64>,
    setting: Option<i64>,
    default: i64,
    min: i64,
    max: i64,
) -> i64 {
    request.or(setting).unwrap_or(default).clamp(min, max)
}

fn resolve_f64_option(
    request: Option<f64>,
    setting: Option<f64>,
    default: f64,
    min: f64,
    max: f64,
) -> f64 {
    request.or(setting).unwrap_or(default).clamp(min, max)
}

fn log_dir_path() -> PathBuf {
    static BASE_DIR: OnceLock<PathBuf> = OnceLock::new();

    let base_dir = BASE_DIR.get_or_init(|| {
        crate::paths::resolve_app_paths()
            .map(|paths| paths.log_dir)
            .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    });

    base_dir.clone()
}

fn info_log_path() -> PathBuf {
    log_dir_path().join(INFO_LOG_FILE)
}

fn error_log_path() -> PathBuf {
    log_dir_path().join(ERROR_LOG_FILE)
}

fn truncate_logs_for_new_run() -> Result<(), AppError> {
    let dir = log_dir_path();
    if let Err(err) = fs::create_dir_all(&dir) {
        return Err(AppError::io(format!(
            "failed to create log dir {}: {err}",
            dir.display()
        )));
    }

    let info_path = info_log_path();
    let error_path = error_log_path();

    if let Err(err) = fs::write(&info_path, "") {
        return Err(AppError::io(format!(
            "failed to truncate info log {}: {err}",
            info_path.display()
        )));
    }
    if let Err(err) = fs::write(&error_path, "") {
        return Err(AppError::io(format!(
            "failed to truncate error log {}: {err}",
            error_path.display()
        )));
    }

    Ok(())
}

fn now_epoch_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn append_log_line(path: &Path, line: &str) {
    if let Err(err) = fs::create_dir_all(log_dir_path()) {
        eprintln!("failed to create log dir: {err}");
        return;
    }

    let mut file = match fs::OpenOptions::new().create(true).append(true).open(path) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("failed to open log file {}: {err}", path.display());
            return;
        }
    };

    if let Err(err) = writeln!(file, "{line}") {
        eprintln!("failed to append log line to {}: {err}", path.display());
    }
}

pub fn log_info(message: String) {
    tracing::info!(target: "backfill", "{message}");
    append_log_line(
        &info_log_path(),
        &format!("{}\t{}", now_epoch_seconds(), message),
    );
}

pub fn log_error(message: String) {
    tracing::error!(target: "backfill", "{message}");
    append_log_line(
        &error_log_path(),
        &format!("{}\t{}", now_epoch_seconds(), message),
    );
}

fn read_log_tail(
    path: &Path,
    level: &str,
    limit: usize,
) -> Result<Vec<BackfillLogEntry>, AppError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)
        .map_err(|e| AppError::io(format!("failed to read log file {}: {e}", path.display())))?;
    let mut lines = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| BackfillLogEntry {
            level: level.to_string(),
            message: line.to_string(),
        })
        .collect::<Vec<_>>();

    if lines.len() > limit {
        lines = lines[lines.len() - limit..].to_vec();
    }

    Ok(lines)
}
#[cfg(test)]
#[path = "backfill_tests.rs"]
mod tests;
