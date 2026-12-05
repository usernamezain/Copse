pub mod migrations;
pub mod queries;
pub mod schema;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};

use crate::APP_NAME;

pub enum DbCommand {
    UpsertText {
        text: String,
        source_app: Option<String>,
    },
    UpsertHtml {
        html: String,
        text: String,
        source_app: Option<String>,
    },
    UpsertFiles {
        paths: Vec<String>,
        source_app: Option<String>,
    },
    UpsertImage {
        saved: crate::images::SavedImage,
        source_app: Option<String>,
    },
    UpdateImageOcr {
        hash: [u8; 32],
        text: String,
    },
}

#[derive(Clone)]
pub struct DbWriter {
    tx: Sender<DbCommand>,
    db_path: PathBuf,
}

pub fn app_data_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "APPDATA environment variable not set".to_string())?;
    Ok(base.join(APP_NAME))
}

pub fn open_connection(db_path: &Path) -> Result<Connection, rusqlite::Error> {
    let mut conn = Connection::open(db_path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    migrations::run_migrations(&mut conn)?;
    Ok(conn)
}

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn upsert_text(
    conn: &Connection,
    text: &str,
    source_app: Option<&str>,
) -> Result<(), rusqlite::Error> {
    let hash = blake3::hash(text.as_bytes());
    let hash_bytes = hash.as_bytes().as_slice();
    let now = now_epoch_ms();
    let byte_size = text.len() as i64;

    let mut stmt = conn.prepare_cached(
        "INSERT INTO items (kind, hash, text_content, byte_size, source_app, created_at, last_used_at, use_count)
         VALUES ('text', ?1, ?2, ?3, ?4, ?5, ?5, 1)
         ON CONFLICT(hash) DO UPDATE SET
           deleted_at = NULL,
           last_used_at = excluded.last_used_at,
           use_count = items.use_count + 1",
    )?;
    stmt.execute(params![hash_bytes, text, byte_size, source_app, now])?;
    Ok(())
}

pub fn upsert_html(
    conn: &Connection,
    html: &str,
    text: &str,
    source_app: Option<&str>,
) -> Result<(), rusqlite::Error> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"html:");
    hasher.update(html.as_bytes());
    let hash = hasher.finalize();
    let now = now_epoch_ms();
    let byte_size = (html.len() + text.len()) as i64;

    let mut stmt = conn.prepare_cached(
        "INSERT INTO items (kind, hash, text_content, html_content, byte_size, source_app, created_at, last_used_at, use_count)
         VALUES ('html', ?1, ?2, ?3, ?4, ?5, ?6, ?6, 1)
         ON CONFLICT(hash) DO UPDATE SET
           deleted_at = NULL,
           last_used_at = excluded.last_used_at,
           use_count = items.use_count + 1",
    )?;
    stmt.execute(params![
        hash.as_bytes().as_slice(),
        text,
        html,
        byte_size,
        source_app,
        now
    ])?;
    Ok(())
}

pub fn upsert_files(
    conn: &Connection,
    paths: &[String],
    source_app: Option<&str>,
) -> Result<(), rusqlite::Error> {
    let files_json = serde_json::to_string(paths).unwrap_or_else(|_| "[]".to_string());
    let text = paths.join("\n");
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"files:");
    hasher.update(files_json.as_bytes());
    let hash = hasher.finalize();
    let now = now_epoch_ms();
    let byte_size = files_json.len() as i64;

    let mut stmt = conn.prepare_cached(
        "INSERT INTO items (kind, hash, text_content, files_json, byte_size, source_app, created_at, last_used_at, use_count)
         VALUES ('files', ?1, ?2, ?3, ?4, ?5, ?6, ?6, 1)
         ON CONFLICT(hash) DO UPDATE SET
           deleted_at = NULL,
           last_used_at = excluded.last_used_at,
           use_count = items.use_count + 1",
    )?;
    stmt.execute(params![
        hash.as_bytes().as_slice(),
        text,
        files_json,
        byte_size,
        source_app,
        now
    ])?;
    Ok(())
}

pub fn upsert_image(
    conn: &Connection,
    saved: &crate::images::SavedImage,
    source_app: Option<&str>,
) -> Result<(), rusqlite::Error> {
    let now = now_epoch_ms();
    let mut stmt = conn.prepare_cached(
        "INSERT INTO items (kind, hash, image_path, thumb_path, width, height, byte_size, source_app, created_at, last_used_at, use_count)
         VALUES ('image', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, 1)
         ON CONFLICT(hash) DO UPDATE SET
           deleted_at = NULL,
           last_used_at = excluded.last_used_at,
           use_count = items.use_count + 1",
    )?;
    stmt.execute(params![
        saved.hash.as_slice(),
        saved.image_path,
        saved.thumb_path,
        saved.width,
        saved.height,
        saved.byte_size,
        source_app,
        now
    ])?;
    Ok(())
}

impl DbWriter {
    pub fn start(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create data directory: {e}"))?;
        }

        let conn = open_connection(&db_path).map_err(|e| format!("Failed to open DB: {e}"))?;
        let (tx, rx) = mpsc::channel::<DbCommand>();
        let tx_ocr = tx.clone();

        thread::Builder::new()
            .name("copse-db-writer".to_string())
            .spawn(move || {
                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        DbCommand::UpsertText { text, source_app } => {
                            let _ = upsert_text(&conn, &text, source_app.as_deref());
                        }
                        DbCommand::UpsertHtml {
                            html,
                            text,
                            source_app,
                        } => {
                            let _ = upsert_html(&conn, &html, &text, source_app.as_deref());
                        }
                        DbCommand::UpsertFiles { paths, source_app } => {
                            let _ = upsert_files(&conn, &paths, source_app.as_deref());
                        }
                        DbCommand::UpsertImage { saved, source_app } => {
                            if upsert_image(&conn, &saved, source_app.as_deref()).is_ok() {
                                let img_path = saved.image_path.clone();
                                let hash = saved.hash;
                                let tx_bg = tx_ocr.clone();
                                let _ = thread::Builder::new().name("copse-ocr".to_string()).spawn(
                                    move || {
                                        if let Some(text) =
                                            crate::ocr::extract_text_from_png(Path::new(&img_path))
                                        {
                                            let _ = tx_bg
                                                .send(DbCommand::UpdateImageOcr { hash, text });
                                        }
                                    },
                                );
                            }
                        }
                        DbCommand::UpdateImageOcr { hash, text } => {
                            let _ = conn.execute(
                                "UPDATE items SET text_content = ?1
                                 WHERE hash = ?2 AND (text_content IS NULL OR text_content = '')",
                                params![text, hash.as_slice()],
                            );
                        }
                    }
                }
            })
            .map_err(|e| format!("Failed to spawn DB writer thread: {e}"))?;

        Ok(Self { tx, db_path })
    }

    pub fn open_readonly(&self) -> Result<Connection, String> {
        open_connection(&self.db_path).map_err(|e| format!("Failed to open DB: {e}"))
    }

    pub fn upsert_text(&self, text: String, source_app: Option<String>) {
        let _ = self.tx.send(DbCommand::UpsertText { text, source_app });
    }

    pub fn upsert_html(&self, html: String, text: String, source_app: Option<String>) {
        let _ = self.tx.send(DbCommand::UpsertHtml {
            html,
            text,
            source_app,
        });
    }

    pub fn upsert_files(&self, paths: Vec<String>, source_app: Option<String>) {
        let _ = self.tx.send(DbCommand::UpsertFiles { paths, source_app });
    }

    pub fn upsert_image(&self, saved: crate::images::SavedImage, source_app: Option<String>) {
        let _ = self.tx.send(DbCommand::UpsertImage { saved, source_app });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_rule_updates_existing_row() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("migrations");

        for i in 0..180 {
            upsert_text(&conn, &format!("item-{i}"), Some("test.exe")).expect("insert");
        }
        for i in 0..20 {
            upsert_text(&conn, &format!("item-{i}"), Some("test.exe")).expect("dup");
        }

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
            .expect("count");
        assert_eq!(count, 180);

        let use_count: i64 = conn
            .query_row(
                "SELECT use_count FROM items WHERE text_content = 'item-0'",
                [],
                |r| r.get(0),
            )
            .expect("use_count");
        assert_eq!(use_count, 2);
    }

    #[test]
    fn fts_trigram_search_and_50k_cap() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("migrations");

        upsert_text(&conn, "hello clipboard manager world", Some("notepad.exe")).expect("insert");
        let hits: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM items_fts WHERE items_fts MATCH '\"clipbo\"'",
                [],
                |r| r.get(0),
            )
            .expect("fts match");
        assert_eq!(hits, 1);

        let long_text = format!("{}TAILMARKER", "a".repeat(50_000));
        upsert_text(&conn, &long_text, None).expect("insert long");
        let tail_hits: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM items_fts WHERE items_fts MATCH '\"TAILMARKER\"'",
                [],
                |r| r.get(0),
            )
            .expect("fts tail");
        assert_eq!(tail_hits, 0);
    }

    #[test]
    fn migrations_set_user_version_and_are_idempotent() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("first");
        let v1: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("v1");
        assert_eq!(v1, 1);

        migrations::run_migrations(&mut conn).expect("second");
        let v2: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("v2");
        assert_eq!(v2, 1);
    }

    #[test]
    fn pins_and_trash_lifecycle() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("migrations");

        upsert_text(&conn, "first", None).expect("ins 1");
        upsert_text(&conn, "second", None).expect("ins 2");

        let first_id: i64 = conn
            .query_row(
                "SELECT id FROM items WHERE text_content = 'first'",
                [],
                |r| r.get(0),
            )
            .expect("id1");
        let second_id: i64 = conn
            .query_row(
                "SELECT id FROM items WHERE text_content = 'second'",
                [],
                |r| r.get(0),
            )
            .expect("id2");

        assert!(queries::toggle_pin(&conn, first_id).expect("pin"));
        let pinned = queries::list_items(&conn, "pinned", None, 15).expect("list pinned");
        assert_eq!(pinned.items.len(), 1);
        assert_eq!(pinned.items[0].id, first_id);

        queries::trash_item(&conn, first_id).expect("trash");
        let history = queries::list_items(&conn, "history", None, 15).expect("list history");
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].id, second_id);
        let pinned_after_trash = queries::list_items(&conn, "pinned", None, 15).expect("pinned");
        assert_eq!(pinned_after_trash.items.len(), 0);

        queries::restore_item(&conn, first_id).expect("restore");
        assert_eq!(
            queries::list_items(&conn, "history", None, 15)
                .expect("restored")
                .items
                .len(),
            2
        );

        let tmp = std::env::temp_dir().join("copse_test_del.png");
        std::fs::write(&tmp, b"png").expect("write tmp");
        conn.execute(
            "UPDATE items SET image_path = ?1 WHERE id = ?2",
            params![tmp.to_string_lossy().as_ref(), second_id],
        )
        .expect("set path");

        queries::delete_permanently(&conn, second_id).expect("perm del");
        assert!(!tmp.exists());

        queries::trash_item(&conn, first_id).expect("trash 1");
        assert_eq!(queries::empty_trash(&conn).expect("empty"), 1);
        assert_eq!(
            queries::list_items(&conn, "trash", None, 15)
                .expect("trash empty")
                .items
                .len(),
            0
        );
    }

    #[test]
    fn html_and_files_capture_and_missing_check() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("migrations");

        upsert_html(&conn, "<b>Hello</b>", "Hello", Some("winword.exe")).expect("html");
        upsert_files(
            &conn,
            &["C:\\nonexistent\\missing_file_12345.txt".to_string()],
            Some("explorer.exe"),
        )
        .expect("files");

        let res = queries::list_items(&conn, "history", None, 15).expect("list");
        assert_eq!(res.items.len(), 2);
        let files_item = res.items.iter().find(|i| i.kind == "files").expect("files");
        assert!(files_item.files_missing);
        let html_item = res.items.iter().find(|i| i.kind == "html").expect("html");
        assert_eq!(html_item.html_content.as_deref(), Some("<b>Hello</b>"));
    }

    #[test]
    fn quick_clear_respects_pins_and_empties_trash() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        migrations::run_migrations(&mut conn).expect("migrations");

        upsert_text(&conn, "keep-pinned", None).expect("ins 1");
        upsert_text(&conn, "drop-1", None).expect("ins 2");
        upsert_text(&conn, "drop-2", None).expect("ins 3");

        let pin_id: i64 = conn
            .query_row(
                "SELECT id FROM items WHERE text_content = 'keep-pinned'",
                [],
                |r| r.get(0),
            )
            .expect("pin_id");
        queries::toggle_pin(&conn, pin_id).expect("pin");

        let trashed = queries::quick_clear(&conn, "unpinned").expect("quick_clear unpinned");
        assert_eq!(trashed, 2);
        assert_eq!(
            queries::list_items(&conn, "history", None, 15)
                .expect("hist")
                .items
                .len(),
            1
        );
        assert_eq!(
            queries::list_items(&conn, "trash", None, 15)
                .expect("trash")
                .items
                .len(),
            2
        );

        let emptied = queries::quick_clear(&conn, "trash").expect("quick_clear trash");
        assert_eq!(emptied, 2);
    }
}
