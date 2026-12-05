use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cursor {
    pub last_used_at: i64,
    pub id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardItem {
    pub id: i64,
    pub kind: String,
    pub text_content: Option<String>,
    pub html_content: Option<String>,
    pub files_json: Option<String>,
    pub files_missing: bool,
    pub image_path: Option<String>,
    pub thumb_path: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub byte_size: i64,
    pub source_app: Option<String>,
    pub pinned: bool,
    pub pin_order: Option<i64>,
    pub deleted_at: Option<i64>,
    pub last_used_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListItemsResponse {
    pub items: Vec<ClipboardItem>,
    pub next_cursor: Option<Cursor>,
    pub total_count: i64,
}

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub(crate) fn map_item(r: &rusqlite::Row<'_>) -> Result<ClipboardItem, rusqlite::Error> {
    let kind: String = r.get(1)?;
    let files_json: Option<String> = r.get(4)?;
    let files_missing = if kind == "files" {
        files_json
            .as_deref()
            .and_then(|j| serde_json::from_str::<Vec<String>>(j).ok())
            .is_some_and(|paths| paths.iter().any(|p| !Path::new(p).exists()))
    } else {
        false
    };

    Ok(ClipboardItem {
        id: r.get(0)?,
        kind,
        text_content: r.get(2)?,
        html_content: r.get(3)?,
        files_json,
        files_missing,
        image_path: r.get(5)?,
        thumb_path: r.get(6)?,
        width: r.get(7)?,
        height: r.get(8)?,
        byte_size: r.get(9)?,
        source_app: r.get(10)?,
        pinned: r.get::<_, i64>(11)? != 0,
        pin_order: r.get(12)?,
        deleted_at: r.get(13)?,
        last_used_at: r.get(14)?,
    })
}

pub fn list_items(
    conn: &Connection,
    tab: &str,
    cursor: Option<Cursor>,
    limit: usize,
) -> Result<ListItemsResponse, rusqlite::Error> {
    let limit = limit.clamp(1, 50);
    let fetch_limit = (limit + 1) as i64;

    let total_count: i64 = match tab {
        "pinned" => conn.query_row(
            "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND pinned = 1",
            [],
            |r| r.get(0),
        )?,
        "trash" => conn.query_row(
            "SELECT COUNT(*) FROM items WHERE deleted_at IS NOT NULL",
            [],
            |r| r.get(0),
        )?,
        _ => conn.query_row(
            "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL",
            [],
            |r| r.get(0),
        )?,
    };

    let mut items = Vec::new();
    match (tab, cursor) {
        ("pinned", Some(c)) => {
            let mut stmt = conn.prepare_cached(
                "SELECT id, kind, text_content, html_content, files_json, image_path, thumb_path, width, height, byte_size, source_app, pinned, pin_order, deleted_at, last_used_at
                 FROM items
                 WHERE deleted_at IS NULL AND pinned = 1
                   AND (COALESCE(pin_order, 0) > ?1 OR (COALESCE(pin_order, 0) = ?1 AND id > ?2))
                 ORDER BY COALESCE(pin_order, 0) ASC, id ASC
                 LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![c.last_used_at, c.id, fetch_limit], map_item)?;
            for row in rows {
                items.push(row?);
            }
        }
        ("pinned", None) => {
            let mut stmt = conn.prepare_cached(
                "SELECT id, kind, text_content, html_content, files_json, image_path, thumb_path, width, height, byte_size, source_app, pinned, pin_order, deleted_at, last_used_at
                 FROM items
                 WHERE deleted_at IS NULL AND pinned = 1
                 ORDER BY COALESCE(pin_order, 0) ASC, id ASC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![fetch_limit], map_item)?;
            for row in rows {
                items.push(row?);
            }
        }
        ("trash", Some(c)) => {
            let mut stmt = conn.prepare_cached(
                "SELECT id, kind, text_content, html_content, files_json, image_path, thumb_path, width, height, byte_size, source_app, pinned, pin_order, deleted_at, last_used_at
                 FROM items
                 WHERE deleted_at IS NOT NULL
                   AND (deleted_at < ?1 OR (deleted_at = ?1 AND id < ?2))
                 ORDER BY deleted_at DESC, id DESC
                 LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![c.last_used_at, c.id, fetch_limit], map_item)?;
            for row in rows {
                items.push(row?);
            }
        }
        ("trash", None) => {
            let mut stmt = conn.prepare_cached(
                "SELECT id, kind, text_content, html_content, files_json, image_path, thumb_path, width, height, byte_size, source_app, pinned, pin_order, deleted_at, last_used_at
                 FROM items
                 WHERE deleted_at IS NOT NULL
                 ORDER BY deleted_at DESC, id DESC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![fetch_limit], map_item)?;
            for row in rows {
                items.push(row?);
            }
        }
        (_, Some(c)) => {
            let mut stmt = conn.prepare_cached(
                "SELECT id, kind, text_content, html_content, files_json, image_path, thumb_path, width, height, byte_size, source_app, pinned, pin_order, deleted_at, last_used_at
                 FROM items
                 WHERE deleted_at IS NULL
                   AND (last_used_at < ?1 OR (last_used_at = ?1 AND id < ?2))
                 ORDER BY last_used_at DESC, id DESC
                 LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![c.last_used_at, c.id, fetch_limit], map_item)?;
            for row in rows {
                items.push(row?);
            }
        }
        (_, None) => {
            let mut stmt = conn.prepare_cached(
                "SELECT id, kind, text_content, html_content, files_json, image_path, thumb_path, width, height, byte_size, source_app, pinned, pin_order, deleted_at, last_used_at
                 FROM items
                 WHERE deleted_at IS NULL
                 ORDER BY last_used_at DESC, id DESC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![fetch_limit], map_item)?;
            for row in rows {
                items.push(row?);
            }
        }
    }

    let has_more = items.len() > limit;
    if has_more {
        items.truncate(limit);
    }

    let next_cursor = if has_more {
        items.last().map(|last| Cursor {
            last_used_at: match tab {
                "pinned" => last.pin_order.unwrap_or(0),
                "trash" => last.deleted_at.unwrap_or(0),
                _ => last.last_used_at,
            },
            id: last.id,
        })
    } else {
        None
    };

    Ok(ListItemsResponse {
        items,
        next_cursor,
        total_count,
    })
}

pub struct PastePayload {
    pub kind: String,
    pub text_content: Option<String>,
    pub html_content: Option<String>,
    pub files_json: Option<String>,
    pub image_path: Option<String>,
}

pub fn get_item_for_paste(
    conn: &Connection,
    id: i64,
) -> Result<Option<PastePayload>, rusqlite::Error> {
    let mut stmt = conn.prepare_cached(
        "SELECT kind, text_content, html_content, files_json, image_path FROM items WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        Ok(Some(PastePayload {
            kind: row.get(0)?,
            text_content: row.get(1)?,
            html_content: row.get(2)?,
            files_json: row.get(3)?,
            image_path: row.get(4)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn toggle_pin(conn: &Connection, id: i64) -> Result<bool, rusqlite::Error> {
    let currently_pinned: i64 =
        conn.query_row("SELECT pinned FROM items WHERE id = ?1", params![id], |r| {
            r.get(0)
        })?;

    if currently_pinned != 0 {
        conn.execute(
            "UPDATE items SET pinned = 0, pin_order = NULL WHERE id = ?1",
            params![id],
        )?;
        Ok(false)
    } else {
        let next_order: i64 = conn.query_row(
            "SELECT COALESCE(MAX(pin_order), 0) + 1 FROM items WHERE pinned = 1",
            [],
            |r| r.get(0),
        )?;
        conn.execute(
            "UPDATE items SET pinned = 1, pin_order = ?1 WHERE id = ?2",
            params![next_order, id],
        )?;
        Ok(true)
    }
}

pub fn reorder_pin(conn: &Connection, id: i64, new_order: i64) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE items SET pin_order = ?1 WHERE id = ?2 AND pinned = 1",
        params![new_order, id],
    )?;
    Ok(())
}

pub fn trash_item(conn: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    let now = now_epoch_ms();
    conn.execute(
        "UPDATE items SET deleted_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(())
}

pub fn restore_item(conn: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE items SET deleted_at = NULL WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

fn remove_file_if_exists(path: Option<&str>) {
    if let Some(p) = path
        && !p.is_empty()
        && Path::new(p).exists()
    {
        let _ = fs::remove_file(p);
    }
}

pub fn delete_permanently(conn: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    let mut stmt = conn.prepare_cached("SELECT image_path, thumb_path FROM items WHERE id = ?1")?;
    let paths: Option<(Option<String>, Option<String>)> = {
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Some((row.get(0)?, row.get(1)?))
        } else {
            None
        }
    };

    conn.execute("DELETE FROM items WHERE id = ?1", params![id])?;

    if let Some((img, thumb)) = paths {
        remove_file_if_exists(img.as_deref());
        remove_file_if_exists(thumb.as_deref());
    }
    Ok(())
}

pub fn empty_trash(conn: &Connection) -> Result<usize, rusqlite::Error> {
    let mut stmt = conn
        .prepare_cached("SELECT image_path, thumb_path FROM items WHERE deleted_at IS NOT NULL")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, Option<String>>(0)?,
            r.get::<_, Option<String>>(1)?,
        ))
    })?;
    let mut paths = Vec::new();
    for row in rows {
        paths.push(row?);
    }

    let deleted = conn.execute("DELETE FROM items WHERE deleted_at IS NOT NULL", [])?;

    for (img, thumb) in paths {
        remove_file_if_exists(img.as_deref());
        remove_file_if_exists(thumb.as_deref());
    }
    Ok(deleted)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageStats {
    pub db_bytes: u64,
    pub images_bytes: u64,
    pub total_items: i64,
    pub trashed_items: i64,
    pub pinned_items: i64,
    pub limit_enabled: bool,
    pub max_items: i64,
    pub max_size_mb: i64,
    pub warn_at_percent: i64,
    pub usage_percent: u64,
    pub limit_hit: bool,
}

fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total += dir_size(&p);
        } else if let Ok(meta) = entry.metadata() {
            total += meta.len();
        }
    }
    total
}

pub fn get_storage_stats(
    conn: &Connection,
    data_dir: &Path,
    settings: &crate::settings::SettingsStore,
) -> Result<StorageStats, rusqlite::Error> {
    let total_items: i64 = conn.query_row(
        "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    let trashed_items: i64 = conn.query_row(
        "SELECT COUNT(*) FROM items WHERE deleted_at IS NOT NULL",
        [],
        |r| r.get(0),
    )?;
    let pinned_items: i64 = conn.query_row(
        "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND pinned = 1",
        [],
        |r| r.get(0),
    )?;

    let db_bytes = fs::metadata(data_dir.join("copse.db"))
        .map(|m| m.len())
        .unwrap_or(0);
    let images_bytes = dir_size(&data_dir.join("images"));

    let limit_enabled = settings.get_bool("storage.enableLimits", false);
    let max_items = settings.get_i64("storage.maxItems", 5000).max(1);
    let max_size_mb = settings.get_i64("storage.maxSizeMb", 250).max(1);
    let warn_at_percent = settings.get_i64("storage.warnAtPercent", 90).clamp(50, 100);

    let item_pct = ((total_items as f64 / max_items as f64) * 100.0).round() as u64;
    let size_pct = (((db_bytes + images_bytes) as f64 / (max_size_mb as f64 * 1024.0 * 1024.0))
        * 100.0)
        .round() as u64;
    let usage_percent = item_pct.max(size_pct);
    let limit_hit = limit_enabled && usage_percent >= warn_at_percent as u64;

    Ok(StorageStats {
        db_bytes,
        images_bytes,
        total_items,
        trashed_items,
        pinned_items,
        limit_enabled,
        max_items,
        max_size_mb,
        warn_at_percent,
        usage_percent,
        limit_hit,
    })
}

pub fn quick_clear(conn: &Connection, scope: &str) -> Result<usize, rusqlite::Error> {
    let now = now_epoch_ms();
    match scope {
        "trash" => empty_trash(conn),
        "unpinned" => conn.execute(
            "UPDATE items SET deleted_at = ?1 WHERE deleted_at IS NULL AND pinned = 0",
            params![now],
        ),
        "oldest_half" => {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL AND pinned = 0",
                [],
                |r| r.get(0),
            )?;
            let to_trash = (count / 2).max(1);
            conn.execute(
                "UPDATE items SET deleted_at = ?1
                 WHERE id IN (
                   SELECT id FROM items WHERE deleted_at IS NULL AND pinned = 0
                   ORDER BY last_used_at ASC, id ASC LIMIT ?2
                 )",
                params![now, to_trash],
            )
        }
        "purge_unpinned" => {
            let mut stmt = conn.prepare_cached(
                "SELECT image_path, thumb_path FROM items WHERE deleted_at IS NULL AND pinned = 0",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, Option<String>>(0)?,
                    r.get::<_, Option<String>>(1)?,
                ))
            })?;
            let mut paths = Vec::new();
            for row in rows {
                paths.push(row?);
            }
            let deleted = conn.execute(
                "DELETE FROM items WHERE deleted_at IS NULL AND pinned = 0",
                [],
            )?;
            for (img, thumb) in paths {
                remove_file_if_exists(img.as_deref());
                remove_file_if_exists(thumb.as_deref());
            }
            Ok(deleted)
        }
        _ => Ok(0),
    }
}

pub fn enforce_storage_limits(
    conn: &Connection,
    settings: &crate::settings::SettingsStore,
) -> Result<(), rusqlite::Error> {
    if !settings.get_bool("storage.enableLimits", false) {
        return Ok(());
    }

    let trash_days = settings.get_i64("storage.autoClearTrashDays", 0);
    if trash_days > 0 {
        let cutoff = now_epoch_ms() - trash_days * 86_400_000;
        let mut stmt = conn.prepare_cached(
            "SELECT image_path, thumb_path FROM items WHERE deleted_at IS NOT NULL AND deleted_at < ?1",
        )?;
        let rows = stmt.query_map(params![cutoff], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
            ))
        })?;
        let mut paths = Vec::new();
        for row in rows {
            paths.push(row?);
        }
        conn.execute(
            "DELETE FROM items WHERE deleted_at IS NOT NULL AND deleted_at < ?1",
            params![cutoff],
        )?;
        for (img, thumb) in paths {
            remove_file_if_exists(img.as_deref());
            remove_file_if_exists(thumb.as_deref());
        }
    }

    if settings.get_bool("storage.autoPruneOnLimit", false) {
        let max_items = settings.get_i64("storage.maxItems", 5000).max(1);
        let active: i64 = conn.query_row(
            "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL",
            [],
            |r| r.get(0),
        )?;
        if active > max_items {
            let excess = active - max_items;
            let now = now_epoch_ms();
            conn.execute(
                "UPDATE items SET deleted_at = ?1
                 WHERE id IN (
                   SELECT id FROM items WHERE deleted_at IS NULL AND pinned = 0
                   ORDER BY last_used_at ASC, id ASC LIMIT ?2
                 )",
                params![now, excess],
            )?;
        }
    }

    Ok(())
}

pub fn clear_all_history(conn: &Connection, data_dir: &Path) -> Result<usize, rusqlite::Error> {
    let deleted = conn.execute("DELETE FROM items", [])?;
    let images_dir = data_dir.join("images");
    if images_dir.exists() {
        let _ = fs::remove_dir_all(&images_dir);
    }
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;");
    Ok(deleted)
}
