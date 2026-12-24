use rusqlite::backup::Backup;
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

use supra_core::{Result, SupraError};

use crate::pool::Database;

/// Perform an atomic online SQLite backup to `dest_path`, then verify `PRAGMA integrity_check`.
pub fn atomic_backup(db: &Database, dest_path: impl AsRef<Path>) -> Result<bool> {
    let dest = dest_path.as_ref();
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| SupraError::Io(e.to_string()))?;
        }
    }

    let tmp_path = dest.with_extension("db.tmp");
    if tmp_path.exists() {
        let _ = std::fs::remove_file(&tmp_path);
    }

    {
        let mut dst_conn =
            Connection::open(&tmp_path).map_err(|e| SupraError::Database(e.to_string()))?;
        {
            let backup = Backup::new(db.conn(), &mut dst_conn)
                .map_err(|e| SupraError::Database(e.to_string()))?;
            backup
                .run_to_completion(5, Duration::from_millis(10), None)
                .map_err(|e| SupraError::Database(e.to_string()))?;
        }

        let check: String = dst_conn
            .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
            .map_err(|e| SupraError::Database(e.to_string()))?;
        if !check.eq_ignore_ascii_case("ok") {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(SupraError::Database(format!(
                "backup integrity check failed: {check}"
            )));
        }
    }

    std::fs::rename(&tmp_path, dest).map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(true)
}

/// Restore a SQLite backup file into the active `target_db` path after verifying integrity.
pub fn atomic_restore(backup_path: impl AsRef<Path>, target_path: impl AsRef<Path>) -> Result<bool> {
    let src_path = backup_path.as_ref();
    let src_conn = Connection::open(src_path).map_err(|e| SupraError::Database(e.to_string()))?;
    let check: String = src_conn
        .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
        .map_err(|e| SupraError::Database(e.to_string()))?;
    if !check.eq_ignore_ascii_case("ok") {
        return Err(SupraError::Database(format!(
            "backup source failed integrity check: {check}"
        )));
    }

    let tmp_target = target_path.as_ref().with_extension("restore.tmp");
    {
        let mut dst_conn =
            Connection::open(&tmp_target).map_err(|e| SupraError::Database(e.to_string()))?;
        let backup = Backup::new(&src_conn, &mut dst_conn)
            .map_err(|e| SupraError::Database(e.to_string()))?;
        backup
            .run_to_completion(5, Duration::from_millis(10), None)
            .map_err(|e| SupraError::Database(e.to_string()))?;
    }
    drop(src_conn);
    std::fs::rename(&tmp_target, target_path.as_ref())
        .map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(true)
}
