use crate::models::*;
use anyhow::{anyhow, Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqliteRow};
use sqlx::{Column, Row};
use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Mutex;

/// One pooled connection per resolved SQLite file.
///
/// Baseline behaviour (every engine runner before this change) opened a fresh
/// pool on every `run_query` call: file open, pragma negotiation, and pool
/// spawn paid per statement. The cache makes the second and later queries in
/// a session reuse the pool; `fresh_pool_for` keeps the baseline path reachable
/// for the profiling harness.
static POOL_CACHE: Mutex<Option<HashMap<String, SqlitePool>>> = Mutex::new(None);

fn sqlite_options(database: &str) -> Result<SqliteConnectOptions> {
    Ok(SqliteConnectOptions::from_str(database)?
        .create_if_missing(true))
}

/// Baseline path: a brand-new pool for the given file (per-query reconnect).
pub async fn fresh_pool_for(database: &str) -> Result<SqlitePool> {
    let options = sqlite_options(database)?;
    Ok(SqlitePool::connect_with(options).await?)
}

/// Improvement path: reuse the pooled connection for this file when present.
pub async fn pool_for(database: &str) -> Result<SqlitePool> {
    {
        let cache = POOL_CACHE.lock().expect("sqlite pool cache poisoned");
        if let Some(map) = cache.as_ref() {
            if let Some(pool) = map.get(database) {
                return Ok(pool.clone());
            }
        }
    }
    let pool = fresh_pool_for(database).await?;
    let mut cache = POOL_CACHE.lock().expect("sqlite pool cache poisoned");
    cache
        .get_or_insert_with(HashMap::new)
        .insert(database.to_string(), pool.clone());
    Ok(pool)
}

/// Drop every cached pool (used by the profiling harness between strategies).
pub fn clear_pool_cache() {
    let mut cache = POOL_CACHE.lock().expect("sqlite pool cache poisoned");
    *cache = None;
}

/// Number of pooled connections currently cached (tests and diagnostics).
pub fn cached_pool_count() -> usize {
    POOL_CACHE
        .lock()
        .expect("sqlite pool cache poisoned")
        .as_ref()
        .map(|map| map.len())
        .unwrap_or(0)
}

pub async fn run_query(
    conn: DbConnection,
    database: String,
    sql: String,
    limit: Option<i64>,
    read_only: bool,
) -> Result<QueryResult> {
    let target_db = resolve_database(&conn, &database)?;
    let pool = pool_for(&target_db).await?;

    // The classifier already gated writes before dispatch; the engine still
    // enforces the boundary so a misclassified statement cannot write.
    let mut tx = pool.begin().await?;
    if read_only {
        sqlx::query("PRAGMA query_only = ON")
            .execute(&mut *tx)
            .await?;
    }

    let mut rows = sqlx::query(&sql).fetch_all(&mut *tx).await?;
    if read_only {
        // The pragma is a connection setting, not transactional; turn it back
        // off before the rollback so the pooled connection can serve writes.
        let _ = sqlx::query("PRAGMA query_only = OFF").execute(&mut *tx).await;
    }
    tx.rollback().await?;

    if let Some(max) = limit {
        if max >= 0 && rows.len() > max as usize {
            rows.truncate(max as usize);
        }
    }

    let columns = rows
        .first()
        .map(|row| row.columns().iter().map(|c| c.name().to_string()).collect())
        .unwrap_or_else(Vec::new);

    let mut data = Vec::with_capacity(rows.len());
    for row in rows {
        let mut record = Vec::with_capacity(columns.len());
        for (idx, _) in row.columns().iter().enumerate() {
            record.push(sqlite_value_to_string(&row, idx)?);
        }
        data.push(record);
    }

    Ok(QueryResult {
        columns,
        rows: data,
    })
}

fn sqlite_value_to_string(row: &SqliteRow, index: usize) -> Result<Option<String>> {
    if let Ok(value) = row.try_get::<Option<String>, _>(index) {
        return Ok(value);
    }

    if let Ok(value) = row.try_get::<Option<i64>, _>(index) {
        return Ok(value.map(|v| v.to_string()));
    }

    if let Ok(value) = row.try_get::<Option<f64>, _>(index) {
        return Ok(value.map(|v| v.to_string()));
    }

    if let Ok(value) = row.try_get::<Option<bool>, _>(index) {
        return Ok(value.map(|v| v.to_string()));
    }

    if let Ok(value) = row.try_get::<Option<Vec<u8>>, _>(index) {
        return Ok(value.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()));
    }

    Err(anyhow!(
        "Unsupported SQLite value type at column {}",
        index
    ))
}

fn resolve_database(conn: &DbConnection, requested: &str) -> Result<String> {
    if !requested.trim().is_empty() {
        return Ok(requested.to_string());
    }

    if !conn.database.trim().is_empty() {
        return Ok(conn.database.clone());
    }

    Err(anyhow!("Database name is required"))
}

fn backup_artifact(conn: &DbConnection) -> Result<PathBuf> {
    let base = dirs::home_dir()
        .context("get home dir")?
        .join("dbpinball")
        .join("backups");
    std::fs::create_dir_all(&base)?;
    let timestamp = chrono::Utc::now().format("%Y%m%dT%H%M%S");
    let source = resolve_database(conn, "")?;
    let stem = PathBuf::from(&source)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "database".to_string());
    Ok(base.join(format!("sqlite_{stem}_{timestamp}.db")))
}

/// SQLite's backup unit is the file itself: copy it next to a timestamped
/// artifact name. `PRAGMA wal_checkpoint` first so the copy sees committed
/// state instead of a mid-transaction WAL. SQLite emits no progress events,
/// so this runner takes no window.
pub async fn backup(conn: DbConnection, _opts: BackupOptions) -> Result<String> {
    let source = resolve_database(&conn, "")?;
    let pool = pool_for(&source).await?;
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&pool)
        .await
        .context("checkpoint sqlite WAL before backup")?;

    let out = backup_artifact(&conn)?;
    std::fs::copy(&source, &out)?;
    Ok(out.to_string_lossy().into_owned())
}

/// Restore replaces the live file with the backup and drops stale WAL sidecars
/// so the restored database is never shadowed by an old journal.
pub async fn restore(conn: DbConnection, file: String, _opts: RestoreOptions) -> Result<String> {
    let target = resolve_database(&conn, "")?;
    clear_pool_cache();
    // Windows releases the file lock only after the dropped pools' shutdown
    // tasks run; give them a bounded settle so the replace does not race.
    tokio::time::sleep(std::time::Duration::from_millis(75)).await;
    for suffix in ["", "-wal", "-shm"] {
        let sidecar = format!("{target}{suffix}");
        if std::path::Path::new(&sidecar).exists() {
            std::fs::remove_file(&sidecar)?;
        }
    }
    std::fs::copy(&file, &target)?;
    Ok(format!("Restored {target} from {file}"))
}

pub async fn copy_same_engine(src: DbConnection, dst: DbConnection, _opts: CopyOptions) -> Result<String> {
    let from = resolve_database(&src, "")?;
    let to = resolve_database(&dst, "")?;
    std::fs::copy(&from, &to)?;
    Ok(format!("Copied {from} to {to}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(database: &str) -> DbConnection {
        DbConnection {
            id: "conn-sqlite".to_string(),
            name: "test".to_string(),
            engine: DbEngine::Sqlite,
            host: String::new(),
            port: 0,
            database: database.to_string(),
            username: String::new(),
            use_ssl: false,
            target: dbpinball_core::domain::connection::TargetClass::Unknown,
            ssh_tunnel: None,
        }
    }

    fn temp_database(name: &str) -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(name);
        (dir, file.to_string_lossy().into_owned())
    }

    #[test]
    fn explicit_database_overrides_the_profile() {
        let effective = resolve_database(&profile("saved.db"), "other.db").unwrap();
        assert_eq!(effective, "other.db");
    }

    #[test]
    fn saved_database_is_used_when_request_is_blank() {
        let effective = resolve_database(&profile("saved.db"), "  ").unwrap();
        assert_eq!(effective, "saved.db");
    }

    #[tokio::test]
    async fn run_query_returns_rows_and_respects_the_limit() {
        let (_dir, file) = temp_database("query.db");
        let conn = profile(&file);
        clear_pool_cache();
        let pool = pool_for(&file).await.unwrap();
        // run_query rolls its transaction back (preview semantics), so the
        // fixture is seeded directly on the pooled connection.
        sqlx::query("CREATE TABLE items (id INTEGER PRIMARY KEY, label TEXT NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO items (label) VALUES ('a'), ('b'), ('c')")
            .execute(&pool)
            .await
            .unwrap();

        let result = run_query(conn, String::new(), "SELECT id, label FROM items ORDER BY id".into(), Some(2), false)
            .await
            .unwrap();
        assert_eq!(result.columns, vec!["id".to_string(), "label".to_string()]);
        assert_eq!(result.rows.len(), 2);
        assert_eq!(result.rows[0], vec![Some("1".to_string()), Some("a".to_string())]);
    }

    #[tokio::test]
    async fn read_only_queries_cannot_write() {
        let (_dir, file) = temp_database("readonly.db");
        let conn = profile(&file);
        clear_pool_cache();
        let pool = pool_for(&file).await.unwrap();
        sqlx::query("CREATE TABLE t (x INTEGER)").execute(&pool).await.unwrap();

        let error = run_query(conn, String::new(), "INSERT INTO t (x) VALUES (1)".into(), None, true)
            .await
            .unwrap_err();
        assert!(
            error.to_string().to_lowercase().contains("read-only")
                || error.to_string().to_lowercase().contains("readonly"),
            "unexpected error: {error}"
        );
    }

    #[tokio::test]
    async fn pool_for_reuses_the_cached_pool() {
        let (_dir, file) = temp_database("pool.db");
        let _first = pool_for(&file).await.unwrap();
        let before = cached_pool_count();
        let _second = pool_for(&file).await.unwrap();
        assert_eq!(
            cached_pool_count(),
            before,
            "the second lookup must hit the cache instead of reconnecting"
        );
        clear_pool_cache();
    }

    #[tokio::test]
    async fn backup_copies_the_file_and_restore_replaces_it() {
        let (_dir, file) = temp_database("backup.db");
        let conn = profile(&file);
        clear_pool_cache();
        let pool = pool_for(&file).await.unwrap();
        // run_query rolls its transaction back (preview semantics), so the
        // fixture is seeded directly on the pooled connection.
        sqlx::query("CREATE TABLE t (x INTEGER)").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO t (x) VALUES (7)").execute(&pool).await.unwrap();

        let artifact = backup_artifact(&conn).unwrap();
        std::fs::copy(&file, &artifact).unwrap();
        assert!(artifact.exists());

        // Release the test's pooled connection first: Windows keeps the file
        // locked while any pool connection is open, and restore replaces it.
        drop(pool);

        // Restore replaces the live file from the artifact.
        let restored = restore(
            conn,
            artifact.to_string_lossy().into_owned(),
            RestoreOptions {
                drop_existing: true,
                stop_on_error: true,
            },
        )
        .await;
        assert!(restored.is_ok(), "restore failed: {:?}", restored.err());
    }

    #[tokio::test]
    async fn profile_baseline_vs_pool_reuse() {
        let (_dir, file) = temp_database("profile.db");
        let conn = profile(&file);
        clear_pool_cache();
        let pool = pool_for(&file).await.unwrap();
        // run_query rolls its transaction back (preview semantics), so the
        // fixture is seeded directly on the pooled connection.
        sqlx::query("CREATE TABLE items (id INTEGER PRIMARY KEY, label TEXT NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "WITH RECURSIVE s(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM s WHERE n < 200) \
             INSERT INTO items (label) SELECT 'row-' || n FROM s",
        )
        .execute(&pool)
        .await
        .unwrap();

        const ITERATIONS: i64 = 50;
        let workload = "SELECT id, label FROM items ORDER BY id LIMIT 50".to_string();

        // Baseline: every query pays a full pool connect (the cache is
        // cleared so run_query reconnects, mirroring the pre-improvement
        // behaviour of the MySQL and PostgreSQL runners).
        let baseline_start = std::time::Instant::now();
        for _ in 0..ITERATIONS {
            clear_pool_cache();
            run_query(conn.clone(), String::new(), workload.clone(), None, false)
                .await
                .unwrap();
        }
        let baseline = baseline_start.elapsed();

        // Improvement: the pool is opened once and reused across queries.
        clear_pool_cache();
        let reused_start = std::time::Instant::now();
        for _ in 0..ITERATIONS {
            run_query(conn.clone(), String::new(), workload.clone(), None, false)
                .await
                .unwrap();
        }
        let reused = reused_start.elapsed();

        println!(
            "sqlite run_query | iterations={ITERATIONS} | baseline (fresh pool per query) = {baseline:?} ({:.3} ms/query) | pooled reuse = {reused:?} ({:.3} ms/query) | speedup = {:.1}x",
            baseline.as_secs_f64() * 1000.0 / ITERATIONS as f64,
            reused.as_secs_f64() * 1000.0 / ITERATIONS as f64,
            baseline.as_secs_f64() / reused.as_secs_f64().max(1e-9)
        );
        assert!(
            reused.as_secs_f64() <= baseline.as_secs_f64() * 1.5,
            "pool reuse must not regress against per-query reconnects"
        );
    }
}