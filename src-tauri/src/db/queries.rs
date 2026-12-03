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
    pub byte_size: i64,
    pub source_app: Option<String>,
    pub pinned: bool,
    pub last_used_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListItemsResponse {
    pub items: Vec<ClipboardItem>,
    pub next_cursor: Option<Cursor>,
    pub total_count: i64,
}

pub fn list_items(
    conn: &Connection,
    _tab: &str,
    cursor: Option<Cursor>,
    limit: usize,
) -> Result<ListItemsResponse, rusqlite::Error> {
    let fetch_limit = (limit.clamp(1, 50) + 1) as i64;

    let total_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM items WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;

    let mut items = Vec::new();
    if let Some(c) = cursor {
        let mut stmt = conn.prepare_cached(
            "SELECT id, kind, text_content, byte_size, source_app, pinned, last_used_at
             FROM items
             WHERE deleted_at IS NULL
               AND (last_used_at < ?1 OR (last_used_at = ?1 AND id < ?2))
             ORDER BY last_used_at DESC, id DESC
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![c.last_used_at, c.id, fetch_limit], |r| {
            Ok(ClipboardItem {
                id: r.get(0)?,
                kind: r.get(1)?,
                text_content: r.get(2)?,
                byte_size: r.get(3)?,
                source_app: r.get(4)?,
                pinned: r.get::<_, i64>(5)? != 0,
                last_used_at: r.get(6)?,
            })
        })?;
        for row in rows {
            items.push(row?);
        }
    } else {
        let mut stmt = conn.prepare_cached(
            "SELECT id, kind, text_content, byte_size, source_app, pinned, last_used_at
             FROM items
             WHERE deleted_at IS NULL
             ORDER BY last_used_at DESC, id DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![fetch_limit], |r| {
            Ok(ClipboardItem {
                id: r.get(0)?,
                kind: r.get(1)?,
                text_content: r.get(2)?,
                byte_size: r.get(3)?,
                source_app: r.get(4)?,
                pinned: r.get::<_, i64>(5)? != 0,
                last_used_at: r.get(6)?,
            })
        })?;
        for row in rows {
            items.push(row?);
        }
    }

    let has_more = items.len() > limit;
    if has_more {
        items.truncate(limit);
    }

    let next_cursor = if has_more {
        items.last().map(|last| Cursor {
            last_used_at: last.last_used_at,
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

pub fn get_item_text(conn: &Connection, id: i64) -> Result<Option<String>, rusqlite::Error> {
    let mut stmt = conn.prepare_cached("SELECT text_content FROM items WHERE id = ?1")?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        Ok(row.get(0)?)
    } else {
        Ok(None)
    }
}
