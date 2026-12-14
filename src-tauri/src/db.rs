use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::path::{Path, PathBuf};

/// Migrations are embedded into the binary at compile time, so the installed
/// app doesn't depend on the source tree being present.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Open (creating if needed) the SQLite database at `db_path` and run migrations.
pub async fn init_pool(db_path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let options = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .foreign_keys(true); // needed for ON DELETE CASCADE

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

/// `path` with `suffix` appended to the file name ("habits.db" -> "habits.db-wal").
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// If there's no database at `db_path` yet but one exists at `legacy_db`
/// (where an older version of the app kept it), copy it across. Copies rather
/// than moves, so the old folder stays as a backup. Returns whether it copied.
pub fn adopt_legacy_db(db_path: &Path, legacy_db: &Path) -> std::io::Result<bool> {
    if db_path.exists() || !legacy_db.exists() {
        return Ok(false);
    }
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // The -wal file holds recent writes not yet merged into the main file.
    // Copy it first and the main file last, so a half-finished copy is
    // retried on the next launch rather than leaving a database missing data.
    let wal = with_suffix(legacy_db, "-wal");
    if wal.exists() {
        std::fs::copy(&wal, with_suffix(db_path, "-wal"))?;
    }
    std::fs::copy(legacy_db, db_path)?;
    Ok(true)
}

/// Fresh in-memory database for tests. A single connection, because every
/// SQLite in-memory connection would otherwise be its own separate database.
#[cfg(test)]
pub async fn test_pool() -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .in_memory(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    MIGRATOR.run(&pool).await.unwrap();
    pool
}

#[cfg(test)]
mod tests {
    use super::*;

    /// New users (and every prebuilt copy of the app) start from scratch:
    /// migrations create empty tables and ship no habits, logs or Luck.
    #[tokio::test]
    async fn a_new_database_starts_empty() {
        let pool = test_pool().await;
        for table in ["habits", "habit_completions", "luck_rolls"] {
            let (n,): (i64,) = sqlx::query_as(&format!("SELECT COUNT(*) FROM {table}"))
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(n, 0, "{table} should be empty");
        }
        let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 16).unwrap();
        let stats = crate::habits::stat_progress(&pool, today).await.unwrap();
        assert_eq!(stats.len(), 7, "seven stats, Luck still secret");
        assert!(stats.iter().all(|s| s.level == 1 && s.xp == 0));
    }

    async fn count(pool: &SqlitePool, table: &str) -> i64 {
        let (n,): (i64,) = sqlx::query_as(&format!("SELECT COUNT(*) FROM {table}"))
            .fetch_one(pool)
            .await
            .unwrap();
        n
    }

    /// 0005 rebuilds `habits` to allow Creativity. Dropping a table that other
    /// tables cascade from must not take their rows with it.
    #[tokio::test]
    async fn adding_creativity_keeps_every_log() {
        let options = SqliteConnectOptions::new().in_memory(true).foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();

        // A database as it was before Creativity, with some history in it.
        let before = Migrator {
            migrations: MIGRATOR.migrations[..4].to_vec().into(),
            ..Migrator::DEFAULT
        };
        before.run(&pool).await.unwrap();
        for sql in [
            "INSERT INTO habits (id, name, primary_stat, secondary_stat) VALUES (1, 'Read', 'intelligence', 'wisdom'), (2, 'Run', 'dexterity', NULL)",
            "INSERT INTO habit_completions (habit_id, date, minutes, difficulty) VALUES (1, '2026-12-01', 30, 2), (1, '2026-12-02', 20, 2), (2, '2026-12-02', 15, 3)",
            "INSERT INTO luck_rolls (habit_id, date, streak, xp) VALUES (1, '2026-12-07', 7, 50)",
            "INSERT INTO quest_completions (date, quest_id, stat, amount, xp) VALUES ('2026-12-02', 'int-read', 'intelligence', 10, 4)",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }
        assert!(
            sqlx::query("UPDATE habits SET primary_stat = 'creativity' WHERE id = 2")
                .execute(&pool)
                .await
                .is_err(),
            "Creativity isn't allowed yet"
        );

        MIGRATOR.run(&pool).await.unwrap();

        for (table, n) in [("habits", 2), ("habit_completions", 3), ("luck_rolls", 1), ("quest_completions", 1)] {
            assert_eq!(count(&pool, table).await, n, "{table} rows kept");
        }
        let (name, primary): (String, String) =
            sqlx::query_as("SELECT name, primary_stat FROM habits WHERE id = 1")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!((name.as_str(), primary.as_str()), ("Read", "intelligence"));

        // Creativity is allowed now; other values still aren't.
        sqlx::query("UPDATE habits SET primary_stat = 'creativity' WHERE id = 2")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO quest_completions (date, quest_id, stat, amount, xp) VALUES ('2026-12-03', 'cre-sketch', 'creativity', 5, 3)")
            .execute(&pool)
            .await
            .unwrap();
        assert!(sqlx::query("UPDATE habits SET primary_stat = 'luck' WHERE id = 2")
            .execute(&pool)
            .await
            .is_err());

        // Foreign keys are back on and still cascade from the rebuilt table,
        // and new habits never reuse an existing id.
        let (fk,): (i64,) = sqlx::query_as("PRAGMA foreign_keys").fetch_one(&pool).await.unwrap();
        assert_eq!(fk, 1);
        let (id,): (i64,) = sqlx::query_as("INSERT INTO habits (name) VALUES ('Draw') RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(id > 2);
        sqlx::query("DELETE FROM habits WHERE id = 1").execute(&pool).await.unwrap();
        assert_eq!(count(&pool, "habit_completions").await, 1, "Read's logs cascade away");
        assert_eq!(count(&pool, "luck_rolls").await, 0);
        let (problems,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM pragma_foreign_key_check")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(problems, 0);
    }

    #[tokio::test]
    async fn legacy_database_is_copied_once() {
        let root = std::env::temp_dir().join(format!(
            "habit_levelling_adopt_{}_{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let legacy = root.join("com.ben.habit_levelling").join("habits.db");
        let current = root.join("com.habitlevelling.app").join("habits.db");

        // Old app: one habit saved.
        let pool = init_pool(&legacy).await.unwrap();
        sqlx::query("INSERT INTO habits (name) VALUES ('Read')")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;

        assert!(adopt_legacy_db(&current, &legacy).unwrap());
        assert!(legacy.exists(), "old copy kept as a backup");
        let pool = init_pool(&current).await.unwrap();
        let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM habits")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(n, 1);
        pool.close().await;

        // Never overwrites a database that already exists.
        assert!(!adopt_legacy_db(&current, &legacy).unwrap());
        // Nothing to copy for a brand-new user.
        let fresh = root.join("other").join("habits.db");
        assert!(!adopt_legacy_db(&fresh, &root.join("missing.db")).unwrap());

        let _ = std::fs::remove_dir_all(&root);
    }
}
