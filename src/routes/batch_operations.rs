// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::services::{auto_tagging, backfill, fingerprint, folder_picker, maintenance};
use crate::AppState;
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;
use std::sync::OnceLock;
use tauri::{Emitter, State};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaggingActionRequest {
    pub request_override: Option<bool>,
    pub settings_default: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchOperationsViewModel {
    pub has_google_api_key: bool,
    pub ai_vision_auto: bool,
    pub ai_batch_size: String,
    pub ai_delay: String,
    pub ai_commit_every: String,
    pub ai_workers: String,
    pub ai_free_tier: bool,
    pub default_batch_size: i64,
    pub default_commit_every: i64,
    pub default_workers: i64,
    pub default_delay: f64,
    /// The designs library root (Data Storage Location). Folder scoping is bounded
    /// strictly to this directory.
    pub data_storage_location: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaggingActionPreview {
    pub enabled: bool,
    pub mode_order: Vec<String>,
}

const KEY_AI_VISION_AUTO: &str = "ai.vision";
const KEY_AI_BATCH_SIZE: &str = "ai.batch_size";
const KEY_AI_DELAY: &str = "ai.delay";
const KEY_AI_GOOGLE_API_KEY: &str = "ai.google_api_key";
const KEY_AI_COMMIT_EVERY: &str = "ai.commit_every";
const KEY_AI_WORKERS: &str = "ai.workers";
const KEY_AI_FREE_TIER: &str = "ai.free_tier";

/// Tauri event name streamed to the frontend during a unified backfill run.
pub const BACKFILL_PROGRESS_EVENT: &str = "backfill-progress";

/// Global app handle used to emit live progress events during a backfill run.
/// Mirrors the bulk-import pattern; set once at app setup.
static BACKFILL_APP_HANDLE: OnceLock<tauri::AppHandle> = OnceLock::new();

/// Register the app handle so backfill runs can stream progress events.
pub fn initialize_backfill_app_handle(app_handle: tauri::AppHandle) {
    let _ = BACKFILL_APP_HANDLE.set(app_handle);
}

fn emit_backfill_progress(progress: &backfill::BackfillProgress) {
    if let Some(handle) = BACKFILL_APP_HANDLE.get() {
        if let Err(error) = handle.emit(BACKFILL_PROGRESS_EVENT, progress) {
            tracing::error!("Failed to emit backfill progress event: {error}");
        }
    }
}

#[tauri::command]
pub async fn get_batch_operations_view_model(
    state: State<'_, AppState>,
) -> Result<BatchOperationsViewModel, String> {
    let pool = state.db_pool()?;
    let mut conn = pool.acquire().await.map_err(|e| e.to_string())?;

    let ai_vision_auto = is_truthy(
        &get_setting_with_default(&mut conn, KEY_AI_VISION_AUTO)
            .await
            .map_err(|e| e.to_string())?,
    );
    let ai_batch_size = get_setting_with_default(&mut conn, KEY_AI_BATCH_SIZE)
        .await
        .map_err(|e| e.to_string())?;
    let ai_delay = get_setting_with_default(&mut conn, KEY_AI_DELAY)
        .await
        .map_err(|e| e.to_string())?;
    let ai_commit_every = get_setting_with_default(&mut conn, KEY_AI_COMMIT_EVERY)
        .await
        .map_err(|e| e.to_string())?;
    let ai_workers = get_setting_with_default(&mut conn, KEY_AI_WORKERS)
        .await
        .map_err(|e| e.to_string())?;
    let ai_free_tier = is_truthy(
        &get_setting_with_default(&mut conn, KEY_AI_FREE_TIER)
            .await
            .map_err(|e| e.to_string())?,
    );

    let google_api_key = get_setting_with_default(&mut conn, KEY_AI_GOOGLE_API_KEY)
        .await
        .map_err(|e| e.to_string())?;
    let has_google_api_key = !google_api_key.trim().is_empty();

    Ok(BatchOperationsViewModel {
        has_google_api_key,
        ai_vision_auto,
        ai_batch_size,
        ai_delay,
        ai_commit_every,
        ai_workers,
        ai_free_tier,
        default_batch_size: 100,
        default_commit_every: 100,
        default_workers: if ai_free_tier { 2 } else { 4 },
        default_delay: if ai_free_tier { 10.0 } else { 5.0 },
        data_storage_location: state
            .paths
            .embroidery_designs_dir
            .to_string_lossy()
            .to_string(),
    })
}

#[tauri::command]
pub async fn run_unified_backfill(
    state: State<'_, AppState>,
    request: backfill::UnifiedBackfillRequest,
) -> Result<backfill::UnifiedBackfillSummary, String> {
    let pool = state.db_pool()?;
    let mut conn = pool.acquire().await.map_err(|e| e.to_string())?;
    let google_api_key = get_setting_with_default(&mut conn, KEY_AI_GOOGLE_API_KEY)
        .await
        .map_err(|e| e.to_string())?;
    let has_api_key = !google_api_key.trim().is_empty();
    drop(conn);

    if let Some(ref actions) = request.actions {
        if let Some(ref tagging) = actions.tagging {
            if tagging.enabled.unwrap_or(true) {
                if let Some(ref modes) = tagging.modes {
                    let requests_ai = modes.iter().any(|m| m == "ai_vision");
                    if requests_ai && !has_api_key {
                        return Err(
                            "Google API key is required for Gemini Vision tagging. Please configure your API key in Admin -> Settings."
                                .to_string(),
                        );
                    }
                }
            }
        }
    }

    backfill::run_unified_backfill_with_progress(
        &state.db_pool()?,
        request,
        has_api_key,
        if has_api_key {
            Some(google_api_key)
        } else {
            None
        },
        &mut |progress| emit_backfill_progress(&progress),
    )
    .await
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn stop_unified_backfill() -> backfill::StopBackfillResult {
    backfill::request_stop()
}

#[tauri::command]
pub async fn get_backfill_log_entries(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<backfill::BackfillLogEntry>, String> {
    backfill::get_backfill_log_entries(&state.db_pool()?, limit.unwrap_or(20)).await
}

/// Count the designs a tagging run with the given scope `action` would process,
/// so the Batch Operations screen can show a pre-flight estimate before the
/// background worker is launched. Uses the same candidate predicate as the
/// backfill pager, so the displayed count always matches what a run will touch.
#[tauri::command]
pub async fn count_tagging_candidates(
    state: State<'_, AppState>,
    action: Option<String>,
    folder_path: Option<String>,
    folder_paths: Option<Vec<String>>,
    include_subfolders: Option<bool>,
    include_archived: Option<bool>,
) -> Result<backfill::TaggingScopeCounts, String> {
    let folder_scopes = backfill::resolve_folder_scopes_from_options(
        folder_paths.as_deref(),
        folder_path.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    backfill::count_tagging_candidates(
        &state.db_pool()?,
        action.as_deref().unwrap_or("tag_untagged"),
        &folder_scopes,
        include_subfolders.unwrap_or(true),
        include_archived.unwrap_or(false),
    )
    .await
    .map_err(|e| e.to_string())
}

/// Browse for one or more folders to scope retagging to. The picker opens at the
/// library root (or a validated start folder under it); when `allow_multi` is
/// true it accepts multiple selections at once. Every returned path is strictly
/// validated to remain inside the Data Storage Location, mirroring the import
/// folder picker.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BrowseTaggingFolderRequest {
    /// Optional absolute path under the library root to start the dialog from.
    pub start_dir: Option<String>,
    /// When true the native picker allows selecting multiple folders at once.
    pub allow_multi: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct BrowseTaggingFolderResult {
    /// The first selected folder (or the only one for single-select picks).
    pub path: Option<String>,
    /// Every selected folder (empty when the user cancelled).
    pub paths: Vec<String>,
    /// Each selected folder relative to the library root (`""` = the root).
    pub relative_paths: Vec<String>,
    pub error: Option<String>,
}

#[tauri::command]
pub fn browse_tagging_folder(
    state: State<'_, AppState>,
    request: Option<BrowseTaggingFolderRequest>,
) -> BrowseTaggingFolderResult {
    let root = state.paths.embroidery_designs_dir.clone();
    let (start_dir, allow_multi) = match request {
        Some(value) => (value.start_dir, value.allow_multi.unwrap_or(true)),
        None => (None, true),
    };

    let start = match start_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(dir) => {
            if !backfill::is_path_under_root(dir, &root) {
                return BrowseTaggingFolderResult {
                    path: None,
                    paths: Vec::new(),
                    relative_paths: Vec::new(),
                    error: Some("Start folder is outside the Data Storage Location.".to_string()),
                };
            }
            Some(dir.to_string())
        }
        None => Some(root.to_string_lossy().to_string()),
    };

    let result = match folder_picker::browse_folder_with_error(start.as_deref(), allow_multi) {
        Ok(result) => result,
        Err(error) => {
            return BrowseTaggingFolderResult {
                path: None,
                paths: Vec::new(),
                relative_paths: Vec::new(),
                error: Some(error.to_string()),
            }
        }
    };

    // Normalise the raw pick into a flat list of selected paths.
    let picked_paths: Vec<String> = if allow_multi {
        result.paths
    } else {
        result.path.iter().cloned().collect()
    };

    if picked_paths.is_empty() {
        return BrowseTaggingFolderResult {
            path: None,
            paths: Vec::new(),
            relative_paths: Vec::new(),
            error: None,
        };
    }

    for picked in &picked_paths {
        if !backfill::is_path_under_root(picked, &root) {
            return BrowseTaggingFolderResult {
                path: None,
                paths: Vec::new(),
                relative_paths: Vec::new(),
                error: Some(format!(
                    "Selected folder is outside the Data Storage Location ({}).",
                    root.to_string_lossy()
                )),
            };
        }
    }

    let relative_paths: Vec<String> = picked_paths
        .iter()
        .map(|p| crate::paths::relative_path_under_root(p, &root))
        .collect();

    BrowseTaggingFolderResult {
        path: picked_paths.first().cloned(),
        paths: picked_paths,
        relative_paths,
        error: None,
    }
}

#[tauri::command]
pub async fn run_stitching_backfill(
    state: State<'_, AppState>,
    clear_stitching_mode: Option<String>,
    batch_size: Option<i64>,
) -> Result<backfill::UnifiedBackfillSummary, String> {
    let request = backfill::UnifiedBackfillRequest {
        actions: Some(backfill::UnifiedBackfillActions {
            tagging: None,
            stitching: Some(backfill::StitchingActionOptions {
                clear_stitching_mode,
                enabled: Some(true),
                missing_previews_only: None,
            }),
            images: None,
            color_counts: None,
            hoop_dimensions: None,
            fingerprinting: None,
        }),
        batch_size,
        commit_every: Some(100),
        workers: Some(1),
        delay_seconds: None,
        vision_delay_seconds: None,
        include_archived: None,
    };
    backfill::run_unified_backfill(&state.db_pool()?, request, false)
        .await
        .map_err(|err| err.to_string())
}

/// Maintenance-only batch run. Performs file-level maintenance tasks (preview
/// generation, colour/stitch-count recalculation, hoop/dimension recalculation)
/// WITHOUT any tagging. Because no tagging action is present, the run processes
/// the entire catalogue — this is the "no tagging selected on Tab 1" case of the
/// two-tab Batch Operations screen.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MaintenanceBatchRequest {
    /// Population scope for every selected task: `"all"` (the whole catalogue) or
    /// `"missing_previews"` (only designs with no stored preview).
    pub scope: Option<String>,
    pub generate_previews: Option<bool>,
    pub recalc_color_counts: Option<bool>,
    pub recalc_hoop_dimensions: Option<bool>,
    pub detect_stitching_tags: Option<bool>,
    pub stitching_clear_mode: Option<String>,
    pub batch_size: Option<i64>,
    pub commit_every: Option<i64>,
    pub workers: Option<i64>,
    #[serde(default)]
    pub include_archived: Option<bool>,
}

#[tauri::command]
pub async fn run_maintenance_batch(
    state: State<'_, AppState>,
    request: Option<MaintenanceBatchRequest>,
) -> Result<backfill::UnifiedBackfillSummary, String> {
    let request = request.unwrap_or_default();
    let generate_previews = request.generate_previews.unwrap_or(false);
    let scope = request
        .scope
        .as_deref()
        .unwrap_or("all")
        .trim()
        .to_ascii_lowercase();
    let missing_previews_only = scope == "missing_previews";

    let backfill_request = backfill::UnifiedBackfillRequest {
        actions: Some(backfill::UnifiedBackfillActions {
            tagging: None,
            stitching: if request.detect_stitching_tags.unwrap_or(false) {
                let clear_mode = request
                    .stitching_clear_mode
                    .as_deref()
                    .unwrap_or("unverified")
                    .to_string();
                Some(backfill::StitchingActionOptions {
                    clear_stitching_mode: Some(clear_mode),
                    enabled: Some(true),
                    missing_previews_only: Some(missing_previews_only),
                })
            } else {
                None
            },
            images: if generate_previews {
                // Scope drives the population: "Entire catalogue" regenerates every
                // preview (`redo = true`); "missing_previews" fills gaps only.
                Some(backfill::ImageActionOptions {
                    redo: Some(!missing_previews_only),
                    enabled: Some(true),
                })
            } else {
                None
            },
            color_counts: if request.recalc_color_counts.unwrap_or(false) {
                Some(backfill::ColorCountsActionOptions {
                    enabled: Some(true),
                    missing_previews_only: Some(missing_previews_only),
                    overwrite: Some(!missing_previews_only),
                })
            } else {
                None
            },
            hoop_dimensions: if request.recalc_hoop_dimensions.unwrap_or(false) {
                Some(backfill::HoopDimensionsActionOptions {
                    enabled: Some(true),
                    missing_previews_only: Some(missing_previews_only),
                    overwrite: Some(!missing_previews_only),
                })
            } else {
                None
            },
            fingerprinting: None,
        }),
        batch_size: request.batch_size,
        commit_every: request.commit_every,
        workers: request.workers,
        delay_seconds: None,
        vision_delay_seconds: None,
        include_archived: request.include_archived,
    };

    backfill::run_unified_backfill_with_progress(
        &state.db_pool()?,
        backfill_request,
        false,
        None,
        &mut |progress| emit_backfill_progress(&progress),
    )
    .await
    .map_err(|err| err.to_string())
}

/// Number of designs with no stored preview (`image_data IS NULL`) — the "missing
/// preview" population used by the Maintenance tab's Target Scope card.
#[tauri::command]
pub async fn count_missing_preview_designs(
    state: State<'_, AppState>,
    include_archived: Option<bool>,
) -> Result<i64, String> {
    backfill::count_missing_previews(&state.db_pool()?, include_archived.unwrap_or(false))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn run_fingerprint_backfill(
    state: State<'_, AppState>,
    commit_every: Option<i64>,
) -> Result<fingerprint::FingerprintSummary, String> {
    fingerprint::run_fingerprint_backfill(&state.db_pool()?, commit_every.unwrap_or(100))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn preview_tagging_action(
    request: TaggingActionRequest,
) -> Result<TaggingActionPreview, String> {
    let precedence = auto_tagging::TaggingPrecedence {
        request_override: request.request_override,
        settings_default: request.settings_default,
        hard_default: true,
    };

    let mode_order = auto_tagging::ordered_modes()
        .iter()
        .map(|mode| format!("{:?}", mode))
        .collect();

    Ok(TaggingActionPreview {
        enabled: auto_tagging::resolve_enabled(&precedence),
        mode_order,
    })
}

async fn get_setting_with_default(
    conn: &mut SqliteConnection,
    key: &str,
) -> Result<String, sqlx::Error> {
    maintenance::get_setting_with_default(conn, key)
        .await
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))
}

fn is_truthy(raw: &str) -> bool {
    maintenance::is_truthy(raw)
}

#[cfg(test)]
#[path = "batch_operations_tests.rs"]
mod tests;
