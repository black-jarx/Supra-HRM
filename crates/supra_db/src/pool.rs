use chrono::Utc;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

use supra_core::{Result, SupraError};

const MIGRATION_0001: &str = include_str!("../../../migrations/0001_init.sql");

/// SQLite database handle with WAL mode, foreign keys enforced, and embedded migrations.
pub struct Database {
    conn: Connection,
    path: PathBuf,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = path.as_ref();
        if let Some(parent) = path_ref.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| SupraError::Io(e.to_string()))?;
            }
        }
        let conn = Connection::open(path_ref).map_err(|e| SupraError::Database(e.to_string()))?;
        let db = Self {
            conn,
            path: path_ref.to_path_buf(),
        };
        db.configure_pragmas(true)?;
        db.run_migrations()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(|e| SupraError::Database(e.to_string()))?;
        let db = Self {
            conn,
            path: PathBuf::from(":memory:"),
        };
        db.configure_pragmas(false)?;
        db.run_migrations()?;
        Ok(db)
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn configure_pragmas(&self, enable_wal: bool) -> Result<()> {
        if enable_wal {
            self.conn
                .pragma_update(None, "journal_mode", "WAL")
                .map_err(|e| SupraError::Database(e.to_string()))?;
        }
        self.conn
            .pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| SupraError::Database(e.to_string()))?;
        self.conn
            .pragma_update(None, "busy_timeout", 5000_i64)
            .map_err(|e| SupraError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn run_migrations(&self) -> Result<()> {
        self.conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
            )
            .map_err(|e| SupraError::Database(e.to_string()))?;

        let applied: bool = self
            .conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
                [],
                |row| row.get(0),
            )
            .map_err(|e| SupraError::Database(e.to_string()))?;

        if !applied {
            self.conn
                .execute_batch(MIGRATION_0001)
                .map_err(|e| SupraError::Database(format!("migration 0001 failed: {e}")))?;
            let now = Utc::now().to_rfc3339();
            self.conn
                .execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
                    [now],
                )
                .map_err(|e| SupraError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub fn integrity_check(&self) -> Result<bool> {
        let result: String = self
            .conn
            .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
            .map_err(|e| SupraError::Database(e.to_string()))?;
        Ok(result.eq_ignore_ascii_case("ok"))
    }
}
