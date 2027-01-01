// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

use super::metadata::ensure_design_exists;
use crate::AppState;
use serde::Serialize;
use sqlx::{QueryBuilder, Sqlite, SqlitePool};
use tauri::State;

pub const MAX_BULK_ARCHIVE_DESIGNS: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct SetDesignArchivedResult {
    pub design_id: i64,
    pub is_archived: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BulkSetArchivedResult {
    pub requested_count: usize,
    pub updated_count: usize,
    pub is_archived: bool,
}

pub(crate) async fn set_design_archived_with_pool(
    pool: &SqlitePool,
    design_id: i64,
    archived: bool,
) -> Result<SetDesignArchivedResult, String> {
    ensure_design_exists(pool, design_id).await?;

    sqlx::query("UPDATE designs SET is_archived = ?, date_updated = datetime('now') WHERE id = ?")
        .bind(if archived { 1 } else { 0 })
        .bind(design_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    let message = if archived {
        "Design archived.".to_string()
    } else {
        "Design unarchived.".to_string()
    };

    Ok(SetDesignArchivedResult {
        design_id,
        is_archived: archived,
        message,
    })
}

pub(crate) async fn bulk_set_designs_archived_with_pool(
    pool: &SqlitePool,
    design_ids: &[i64],
    archived: bool,
) -> Result<BulkSetArchivedResult, String> {
    if design_ids.is_empty() {
        return Ok(BulkSetArchivedResult {
            requested_count: 0,
            updated_count: 0,
            is_archived: archived,
        });
    }

    if design_ids.len() > MAX_BULK_ARCHIVE_DESIGNS {
        return Err(format!(
            "Cannot archive or unarchive more than {} designs in a single batch operation.",
            MAX_BULK_ARCHIVE_DESIGNS
        ));
    }

    let mut deduped: Vec<i64> = design_ids.to_vec();
    deduped.sort_unstable();
    deduped.dedup();
    let requested_count = deduped.len();

    let mut query = QueryBuilder::<Sqlite>::new("UPDATE designs SET is_archived = ");
    query.push_bind(if archived { 1 } else { 0 });
    query.push(", date_updated = datetime('now') WHERE id IN (");
    {
        let mut separated = query.separated(", ");
        for id in &deduped {
            separated.push_bind(*id);
        }
    }
    query.push(")");

    let result = query
        .build()
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(BulkSetArchivedResult {
        requested_count,
        updated_count: result.rows_affected() as usize,
        is_archived: archived,
    })
}

#[tauri::command]
pub async fn set_design_archived(
    state: State<'_, AppState>,
    design_id: i64,
    archived: bool,
) -> Result<SetDesignArchivedResult, String> {
    set_design_archived_with_pool(&state.db_pool()?, design_id, archived).await
}

#[tauri::command]
pub async fn bulk_set_designs_archived(
    state: State<'_, AppState>,
    design_ids: Vec<i64>,
    archived: bool,
) -> Result<BulkSetArchivedResult, String> {
    bulk_set_designs_archived_with_pool(&state.db_pool()?, &design_ids, archived).await
}
