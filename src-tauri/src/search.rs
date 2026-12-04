use rusqlite::{Connection, ToSql, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::db::queries::{ClipboardItem, Cursor, ListItemsResponse, map_item};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchFilters {
    pub kind: Option<String>,
    pub pinned: Option<bool>,
    pub source_app: Option<String>,
    pub date_from: Option<i64>,
    pub date_to: Option<i64>,
    #[serde(default)]
    pub include_trash: bool,
}

fn escape_fts5_phrase(q: &str) -> String {
    format!("\"{}\"", q.replace('"', "\"\""))
}

pub fn search_items(
    conn: &Connection,
    query: &str,
    filters: &SearchFilters,
    cursor: Option<Cursor>,
    limit: usize,
) -> Result<ListItemsResponse, rusqlite::Error> {
    let limit = limit.clamp(1, 50);
    let fetch_limit = (limit + 1) as i64;
    let trimmed = query.trim();

    let mut conditions = Vec::new();
    let mut bind_values: Vec<Box<dyn ToSql>> = Vec::new();

    if filters.include_trash {
        conditions.push("i.deleted_at IS NOT NULL".to_string());
    } else {
        conditions.push("i.deleted_at IS NULL".to_string());
    }

    if let Some(ref kind) = filters.kind
        && !kind.is_empty()
    {
        conditions.push(format!("i.kind = ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(kind.clone()));
    }

    if let Some(pinned) = filters.pinned {
        conditions.push(format!("i.pinned = ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(if pinned { 1i64 } else { 0i64 }));
    }

    if let Some(ref app) = filters.source_app
        && !app.is_empty()
    {
        conditions.push(format!("i.source_app = ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(app.clone()));
    }

    if let Some(from) = filters.date_from {
        conditions.push(format!("i.last_used_at >= ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(from));
    }

    if let Some(to) = filters.date_to {
        conditions.push(format!("i.last_used_at <= ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(to));
    }

    let char_count = trimmed.chars().count();
    let use_fts = char_count >= 3;
    let mut from_clause = String::from("FROM items i");

    if use_fts {
        from_clause.push_str(" JOIN items_fts f ON f.rowid = i.id");
        conditions.push(format!("items_fts MATCH ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(escape_fts5_phrase(trimmed)));
    } else if char_count > 0 {
        let like_pattern = format!("%{trimmed}%");
        let p_idx = bind_values.len() + 1;
        conditions.push(format!(
            "i.id IN (SELECT id FROM items ORDER BY last_used_at DESC, id DESC LIMIT 2000) AND (i.text_content LIKE ?{p_idx} OR i.source_app LIKE ?{p_idx})"
        ));
        bind_values.push(Box::new(like_pattern));
    }

    let count_sql = format!(
        "SELECT COUNT(*) {from_clause} WHERE {}",
        conditions.join(" AND ")
    );
    let total_count: i64 = conn.query_row(
        &count_sql,
        params_from_iter(bind_values.iter().map(|b| b.as_ref())),
        |r| r.get(0),
    )?;

    if let Some(c) = cursor {
        let p1 = bind_values.len() + 1;
        let p2 = bind_values.len() + 2;
        conditions.push(format!(
            "(i.last_used_at < ?{p1} OR (i.last_used_at = ?{p1} AND i.id < ?{p2}))"
        ));
        bind_values.push(Box::new(c.last_used_at));
        bind_values.push(Box::new(c.id));
    }

    let limit_idx = bind_values.len() + 1;
    bind_values.push(Box::new(fetch_limit));

    let select_sql = format!(
        "SELECT i.id, i.kind, i.text_content, i.html_content, i.files_json, i.image_path, i.thumb_path, i.width, i.height, i.byte_size, i.source_app, i.pinned, i.pin_order, i.deleted_at, i.last_used_at
         {from_clause}
         WHERE {}
         ORDER BY i.last_used_at DESC, i.id DESC
         LIMIT ?{limit_idx}",
        conditions.join(" AND ")
    );

    let mut stmt = conn.prepare(&select_sql)?;
    let rows = stmt.query_map(
        params_from_iter(bind_values.iter().map(|b| b.as_ref())),
        map_item,
    )?;

    let mut items: Vec<ClipboardItem> = Vec::new();
    for row in rows {
        items.push(row?);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{migrations, queries, upsert_text};

    #[test]
    fn search_supports_short_fallback_trigram_filters_and_trash_exclusion() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("migrations");

        upsert_text(&conn, "alpha_clipboard_beta", Some("code.exe")).expect("ins 1");
        upsert_text(&conn, "gamma_secret_delta", Some("notepad.exe")).expect("ins 2");
        upsert_text(&conn, "ab_short_match", Some("code.exe")).expect("ins 3");

        let id2: i64 = conn
            .query_row(
                "SELECT id FROM items WHERE text_content = 'gamma_secret_delta'",
                [],
                |r| r.get(0),
            )
            .expect("id2");
        queries::trash_item(&conn, id2).expect("trash 2");

        // 1-2 char fallback
        let short_res =
            search_items(&conn, "ab", &SearchFilters::default(), None, 15).expect("short");
        assert_eq!(short_res.items.len(), 1);
        assert_eq!(
            short_res.items[0].text_content.as_deref(),
            Some("ab_short_match")
        );

        // 3+ char trigram mid-word
        let tri_res =
            search_items(&conn, "clipbo", &SearchFilters::default(), None, 15).expect("tri");
        assert_eq!(tri_res.items.len(), 1);
        assert_eq!(
            tri_res.items[0].text_content.as_deref(),
            Some("alpha_clipboard_beta")
        );

        // Trashed item excluded by default
        let trashed_hidden =
            search_items(&conn, "secret", &SearchFilters::default(), None, 15).expect("hidden");
        assert_eq!(trashed_hidden.items.len(), 0);

        // Included when include_trash = true
        let trashed_shown = search_items(
            &conn,
            "secret",
            &SearchFilters {
                include_trash: true,
                ..Default::default()
            },
            None,
            15,
        )
        .expect("shown");
        assert_eq!(trashed_shown.items.len(), 1);
    }

    #[test]
    #[ignore]
    fn perf_100k_search_and_capture() {
        let dir = std::env::temp_dir().join("copse_perf_100k");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let db_path = dir.join("perf.db");
        let mut conn = crate::db::open_connection(&db_path).expect("open");

        let tx = conn.transaction().expect("tx");
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO items (kind, hash, text_content, byte_size, source_app, created_at, last_used_at, use_count)
                     VALUES ('text', ?1, ?2, ?3, 'perf.exe', ?4, ?4, 1)",
                )
                .expect("prep");
            for i in 0..100_000i64 {
                let text = if i == 50_000 {
                    "needle_copse_unique_target_match".to_string()
                } else {
                    format!("benchmark clipboard entry number {i} lorem ipsum dolor sit amet")
                };
                let hash = blake3::hash(text.as_bytes());
                stmt.execute(rusqlite::params![
                    hash.as_bytes().as_slice(),
                    text,
                    text.len() as i64,
                    1_700_000_000_000i64 + i
                ])
                .expect("ins");
            }
        }
        tx.commit().expect("commit");

        let t_search = std::time::Instant::now();
        let res = search_items(&conn, "unique_target", &SearchFilters::default(), None, 15)
            .expect("search");
        let search_ms = t_search.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(res.items.len(), 1);
        println!("PERF search_100k_ms={search_ms:.2}");
        assert!(search_ms < 30.0, "Search {search_ms:.2} ms exceeded 30 ms");

        let t_text = std::time::Instant::now();
        upsert_text(&conn, "fresh capture text item", Some("notepad.exe")).expect("upsert");
        let text_ms = t_text.elapsed().as_secs_f64() * 1000.0;
        println!("PERF capture_text_ms={text_ms:.2}");
        assert!(
            text_ms < 50.0,
            "Text capture {text_ms:.2} ms exceeded 50 ms"
        );

        let img_4k = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            3840,
            2160,
            image::Rgba([43, 74, 31, 255]),
        ));
        let t_img = std::time::Instant::now();
        let _saved = crate::images::encode::save_dynamic_image(&dir, &img_4k).expect("save 4k");
        let img_ms = t_img.elapsed().as_secs_f64() * 1000.0;
        println!("PERF capture_4k_ms={img_ms:.2}");
        assert!(img_ms < 300.0, "4K capture {img_ms:.2} ms exceeded 300 ms");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
