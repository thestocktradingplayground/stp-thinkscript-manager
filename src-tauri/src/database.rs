use rusqlite::{Connection, params};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
    pub path: PathBuf,
}

impl Database {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let conn = Connection::open(&path)
            .map_err(|e| format!("Failed to open database: {}", e))?;

        let db = Database {
            conn: Mutex::new(conn),
            path,
        };
        db.initialize()?;
        Ok(db)
    }

    fn initialize(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        conn.execute_batch("
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;
        ").map_err(|e| format!("PRAGMA error: {}", e))?;

        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS scripts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                uuid TEXT,
                name TEXT NOT NULL,
                type TEXT NOT NULL,
                origin TEXT NOT NULL,
                origin_installation TEXT,
                tos_version TEXT,
                current_version_id INTEGER,
                tags TEXT DEFAULT '[]',
                notes TEXT DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                is_archived INTEGER DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS script_versions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                script_id INTEGER NOT NULL REFERENCES scripts(id),
                version_num INTEGER NOT NULL,
                source_code TEXT,
                original_encoded TEXT NOT NULL,
                encoding_format TEXT NOT NULL,
                decode_error TEXT,
                content_hash TEXT,
                original_hash TEXT NOT NULL,
                tos_version TEXT,
                source_origin TEXT NOT NULL,
                char_count INTEGER,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                UNIQUE(script_id, version_num)
            );

            CREATE TABLE IF NOT EXISTS scan_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                scan_type TEXT NOT NULL,
                tos_path TEXT,
                scripts_found INTEGER DEFAULT 0,
                scripts_new INTEGER DEFAULT 0,
                scripts_modified INTEGER DEFAULT 0,
                scripts_unchanged INTEGER DEFAULT 0,
                scripts_errored INTEGER DEFAULT 0,
                errors TEXT DEFAULT '[]',
                started_at TEXT NOT NULL DEFAULT (datetime('now')),
                completed_at TEXT,
                status TEXT DEFAULT 'running'
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_scripts_uuid ON scripts(uuid);
            CREATE INDEX IF NOT EXISTS idx_scripts_name ON scripts(name);
            CREATE INDEX IF NOT EXISTS idx_scripts_type ON scripts(type);
            CREATE INDEX IF NOT EXISTS idx_script_versions_script_id ON script_versions(script_id);
            CREATE INDEX IF NOT EXISTS idx_script_versions_content_hash ON script_versions(content_hash);
            CREATE INDEX IF NOT EXISTS idx_script_versions_original_hash ON script_versions(original_hash);
        ").map_err(|e| format!("Schema creation error: {}", e))?;

        // Immutability triggers for script_versions
        conn.execute_batch("
            CREATE TRIGGER IF NOT EXISTS prevent_version_update
            BEFORE UPDATE ON script_versions
            BEGIN
                SELECT RAISE(ABORT, 'script_versions is immutable: UPDATE not allowed');
            END;

            CREATE TRIGGER IF NOT EXISTS prevent_version_delete
            BEFORE DELETE ON script_versions
            BEGIN
                SELECT RAISE(ABORT, 'script_versions is immutable: DELETE not allowed');
            END;

            CREATE TRIGGER IF NOT EXISTS auto_set_current_version
            AFTER INSERT ON script_versions
            BEGIN
                UPDATE scripts SET current_version_id = NEW.id, updated_at = datetime('now')
                WHERE id = NEW.script_id;
            END;
        ").map_err(|e| format!("Trigger creation error: {}", e))?;

        Ok(())
    }

    /// Import a script into the database. Returns (script_id, is_new).
    /// If the script already exists (by uuid+origin_installation) with the same content, skip.
    /// If content differs, create a new version.
    pub fn import_script(
        &self,
        uuid: &str,
        name: &str,
        script_type: &str,
        origin: &str,
        origin_installation: &str,
        tos_version: &str,
        source_code: Option<&str>,
        original_encoded: &str,
        encoding_format: &str,
        decode_error: Option<&str>,
        content_hash: Option<&str>,
        original_hash: &str,
        source_origin: &str,
    ) -> Result<ImportResult, String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        // Check for existing script by uuid + origin_installation
        let existing: Option<(i64, Option<i64>)> = if !uuid.is_empty() {
            conn.query_row(
                "SELECT id, current_version_id FROM scripts WHERE uuid = ?1 AND origin_installation = ?2",
                params![uuid, origin_installation],
                |row| Ok((row.get(0)?, row.get(1)?)),
            ).ok()
        } else {
            None
        };

        if let Some((script_id, current_version_id)) = existing {
            // Check if content is identical (by original_hash)
            if let Some(cv_id) = current_version_id {
                let existing_hash: Option<String> = conn.query_row(
                    "SELECT original_hash FROM script_versions WHERE id = ?1",
                    params![cv_id],
                    |row| row.get(0),
                ).ok();

                if existing_hash.as_deref() == Some(original_hash) {
                    return Ok(ImportResult::Unchanged(script_id));
                }
            }

            // Content differs — create new version
            let version_num = self.next_version_num(&conn, script_id)?;
            let char_count = source_code.map(|s| s.len() as i64);

            conn.execute(
                "INSERT INTO script_versions (script_id, version_num, source_code, original_encoded, encoding_format, decode_error, content_hash, original_hash, tos_version, source_origin, char_count)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![script_id, version_num, source_code, original_encoded, encoding_format, decode_error, content_hash, original_hash, tos_version, source_origin, char_count],
            ).map_err(|e| format!("Insert version error: {}", e))?;

            Ok(ImportResult::Modified(script_id))
        } else {
            // New script
            conn.execute(
                "INSERT INTO scripts (uuid, name, type, origin, origin_installation, tos_version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![if uuid.is_empty() { None } else { Some(uuid) }, name, script_type, origin, origin_installation, tos_version],
            ).map_err(|e| format!("Insert script error: {}", e))?;

            let script_id = conn.last_insert_rowid();
            let char_count = source_code.map(|s| s.len() as i64);

            conn.execute(
                "INSERT INTO script_versions (script_id, version_num, source_code, original_encoded, encoding_format, decode_error, content_hash, original_hash, tos_version, source_origin, char_count)
                 VALUES (?1, 1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![script_id, source_code, original_encoded, encoding_format, decode_error, content_hash, original_hash, tos_version, source_origin, char_count],
            ).map_err(|e| format!("Insert first version error: {}", e))?;

            Ok(ImportResult::New(script_id))
        }
    }

    fn next_version_num(&self, conn: &Connection, script_id: i64) -> Result<i64, String> {
        let max: Option<i64> = conn.query_row(
            "SELECT MAX(version_num) FROM script_versions WHERE script_id = ?1",
            params![script_id],
            |row| row.get(0),
        ).map_err(|e| format!("Query version_num error: {}", e))?;
        Ok(max.unwrap_or(0) + 1)
    }

    /// Load all scripts with their current version for display.
    pub fn get_all_scripts(&self) -> Result<Vec<ScriptRow>, String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        let mut stmt = conn.prepare(
            "SELECT s.id, s.uuid, s.name, s.type, s.origin, s.tos_version, s.tags, s.notes, s.is_archived,
                    v.source_code, v.content_hash, v.original_hash, v.char_count, v.version_num, v.encoding_format
             FROM scripts s
             LEFT JOIN script_versions v ON v.id = s.current_version_id
             ORDER BY LOWER(s.name)"
        ).map_err(|e| format!("Prepare error: {}", e))?;

        let rows = stmt.query_map([], |row| {
            Ok(ScriptRow {
                id: row.get(0)?,
                uuid: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                name: row.get(2)?,
                script_type: row.get(3)?,
                origin: row.get(4)?,
                tos_version: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                tags: row.get::<_, Option<String>>(6)?.unwrap_or_else(|| "[]".to_string()),
                notes: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
                is_archived: row.get::<_, i64>(8)? != 0,
                source_code: row.get::<_, Option<String>>(9)?.unwrap_or_default(),
                content_hash: row.get::<_, Option<String>>(10)?.unwrap_or_default(),
                original_hash: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
                char_count: row.get::<_, Option<i64>>(12)?.unwrap_or(0),
                version_num: row.get::<_, Option<i64>>(13)?.unwrap_or(0),
                encoding_format: row.get::<_, Option<String>>(14)?.unwrap_or_default(),
            })
        }).map_err(|e| format!("Query error: {}", e))?;

        let mut scripts = Vec::new();
        for row in rows {
            scripts.push(row.map_err(|e| format!("Row error: {}", e))?);
        }
        Ok(scripts)
    }

    /// Get version history for a script.
    pub fn get_versions(&self, script_id: i64) -> Result<Vec<VersionRow>, String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        let mut stmt = conn.prepare(
            "SELECT id, version_num, source_code, content_hash, original_hash, char_count, source_origin, tos_version, created_at, encoding_format
             FROM script_versions WHERE script_id = ?1 ORDER BY version_num DESC"
        ).map_err(|e| format!("Prepare error: {}", e))?;

        let rows = stmt.query_map(params![script_id], |row| {
            Ok(VersionRow {
                id: row.get(0)?,
                version_num: row.get(1)?,
                source_code: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                content_hash: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                original_hash: row.get(4)?,
                char_count: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
                source_origin: row.get(6)?,
                tos_version: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
                created_at: row.get(8)?,
                encoding_format: row.get(9)?,
            })
        }).map_err(|e| format!("Query error: {}", e))?;

        let mut versions = Vec::new();
        for row in rows {
            versions.push(row.map_err(|e| format!("Row error: {}", e))?);
        }
        Ok(versions)
    }

    /// Record a scan in scan_history. Returns scan_id.
    pub fn start_scan(&self, scan_type: &str, tos_path: &str) -> Result<i64, String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.execute(
            "INSERT INTO scan_history (scan_type, tos_path) VALUES (?1, ?2)",
            params![scan_type, tos_path],
        ).map_err(|e| format!("Insert scan error: {}", e))?;
        Ok(conn.last_insert_rowid())
    }

    /// Complete a scan record.
    pub fn complete_scan(&self, scan_id: i64, found: i64, new: i64, modified: i64, unchanged: i64, errored: i64, status: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.execute(
            "UPDATE scan_history SET scripts_found=?2, scripts_new=?3, scripts_modified=?4, scripts_unchanged=?5, scripts_errored=?6, completed_at=datetime('now'), status=?7 WHERE id=?1",
            params![scan_id, found, new, modified, unchanged, errored, status],
        ).map_err(|e| format!("Update scan error: {}", e))?;
        Ok(())
    }

    /// Get script count.
    pub fn script_count(&self) -> Result<i64, String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.query_row("SELECT COUNT(*) FROM scripts", [], |row| row.get(0))
            .map_err(|e| format!("Count error: {}", e))
    }

    /// Get version count.
    pub fn version_count(&self) -> Result<i64, String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.query_row("SELECT COUNT(*) FROM script_versions", [], |row| row.get(0))
            .map_err(|e| format!("Count error: {}", e))
    }

    /// Update tags for a script.
    pub fn update_tags(&self, script_id: i64, tags: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.execute(
            "UPDATE scripts SET tags = ?2, updated_at = datetime('now') WHERE id = ?1",
            params![script_id, tags],
        ).map_err(|e| format!("Update tags error: {}", e))?;
        Ok(())
    }

    /// Update notes for a script.
    pub fn update_notes(&self, script_id: i64, notes: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.execute(
            "UPDATE scripts SET notes = ?2, updated_at = datetime('now') WHERE id = ?1",
            params![script_id, notes],
        ).map_err(|e| format!("Update notes error: {}", e))?;
        Ok(())
    }
}

pub enum ImportResult {
    New(i64),
    Modified(i64),
    Unchanged(i64),
}

#[derive(Debug)]
pub struct ScriptRow {
    pub id: i64,
    pub uuid: String,
    pub name: String,
    pub script_type: String,
    pub origin: String,
    pub tos_version: String,
    pub tags: String,
    pub notes: String,
    pub is_archived: bool,
    pub source_code: String,
    pub content_hash: String,
    pub original_hash: String,
    pub char_count: i64,
    pub version_num: i64,
    pub encoding_format: String,
}

#[derive(Debug)]
pub struct VersionRow {
    pub id: i64,
    pub version_num: i64,
    pub source_code: String,
    pub content_hash: String,
    pub original_hash: String,
    pub char_count: i64,
    pub source_origin: String,
    pub tos_version: String,
    pub created_at: String,
    pub encoding_format: String,
}
