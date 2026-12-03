pub const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS items (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL CHECK(kind IN ('text','html','image','files')),
  hash BLOB NOT NULL UNIQUE,
  text_content TEXT,
  html_content TEXT,
  image_path TEXT,
  thumb_path TEXT,
  width INTEGER,
  height INTEGER,
  files_json TEXT,
  byte_size INTEGER NOT NULL,
  source_app TEXT,
  pinned INTEGER NOT NULL DEFAULT 0,
  pin_order INTEGER,
  deleted_at INTEGER,
  created_at INTEGER NOT NULL,
  last_used_at INTEGER NOT NULL,
  use_count INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_items_recent ON items(deleted_at, last_used_at DESC, id DESC);
CREATE INDEX IF NOT EXISTS idx_items_pinned ON items(pin_order) WHERE pinned = 1;

CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
  text_content,
  source_app,
  content='items',
  content_rowid='id',
  tokenize='trigram'
);

CREATE TRIGGER IF NOT EXISTS items_ai AFTER INSERT ON items BEGIN
  INSERT INTO items_fts(rowid, text_content, source_app)
  VALUES (new.id, substr(coalesce(new.text_content, ''), 1, 50000), new.source_app);
END;

CREATE TRIGGER IF NOT EXISTS items_ad AFTER DELETE ON items BEGIN
  INSERT INTO items_fts(items_fts, rowid, text_content, source_app)
  VALUES ('delete', old.id, substr(coalesce(old.text_content, ''), 1, 50000), old.source_app);
END;

CREATE TRIGGER IF NOT EXISTS items_au AFTER UPDATE ON items BEGIN
  INSERT INTO items_fts(items_fts, rowid, text_content, source_app)
  VALUES ('delete', old.id, substr(coalesce(old.text_content, ''), 1, 50000), old.source_app);
  INSERT INTO items_fts(rowid, text_content, source_app)
  VALUES (new.id, substr(coalesce(new.text_content, ''), 1, 50000), new.source_app);
END;
"#;
