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

impl DbWriter {
    pub fn start(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create data directory: {e}"))?;
        }

        let conn = open_connection(&db_path).map_err(|e| format!("Failed to open DB: {e}"))?;
        let (tx, rx) = mpsc::channel::<DbCommand>();

        thread::Builder::new()
            .name("copse-db-writer".to_string())
            .spawn(move || {
                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        DbCommand::UpsertText { text, source_app } => {
                            let _ = upsert_text(&conn, &text, source_app.as_deref());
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
}
