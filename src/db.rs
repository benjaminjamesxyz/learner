//! SQLite-backed persistent storage for scalable lesson management.
//! Keeps memory usage constant (O(1)) regardless of whether there are 15 or 10,000 lessons.

use crate::state::{Lesson, LessonMeta, Question, Settings};
use rusqlite::{params, Connection};
use std::fs;
use std::path::PathBuf;

pub fn db_path() -> PathBuf {
    // LEARNER_DB_PATH wins; EMBEDDED_LEARNER_DB_PATH kept as a deprecated alias.
    for var in ["LEARNER_DB_PATH", "EMBEDDED_LEARNER_DB_PATH"] {
        if let Ok(override_path) = std::env::var(var) {
            if !override_path.trim().is_empty() {
                return PathBuf::from(override_path.trim());
            }
        }
    }
    let path = crate::state::app_data_dir().join("learner.db");
    let old = path.with_file_name("embedded_learner.db");
    // One-time rename: keep the pre-rename database.
    if !path.exists() && old.exists() && fs::rename(&old, &path).is_err() {
        return old;
    }
    path
}

pub fn open_connection_at(path: &std::path::Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(path).map_err(|e| format!("failed to open sqlite db: {e}"))?;
    // Enable Write-Ahead Logging (WAL) for concurrent read performance and fast disk writes
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "cache_size", -8192i32)
        .map_err(|e| e.to_string())?; // 8MB page cache
    conn.pragma_update(None, "mmap_size", 268435456i64)
        .map_err(|e| e.to_string())?; // 256MB mmap
    conn.busy_timeout(std::time::Duration::from_millis(1000))
        .map_err(|e| e.to_string())?;
    Ok(conn)
}

pub fn open_connection() -> Result<Connection, String> {
    open_connection_at(&db_path())
}

pub fn init_schema_only(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS lessons (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            summary TEXT,
            body TEXT NOT NULL,
            quiz_json TEXT,
            related_json TEXT,
            from_topic TEXT,
            created_at INTEGER,
            domain TEXT NOT NULL DEFAULT 'embedded'
        );
        "#,
    )
    .map_err(|e| format!("failed to init schema: {e}"))?;
    // Migration for databases created before domains existed. Best-effort:
    // "duplicate column name" on already-migrated DBs is ignored.
    let _ = conn.execute(
        "ALTER TABLE lessons ADD COLUMN domain TEXT NOT NULL DEFAULT 'embedded'",
        [],
    );
    conn.execute_batch(
        r#"
        CREATE INDEX IF NOT EXISTS idx_lessons_created_at ON lessons (created_at);
        CREATE INDEX IF NOT EXISTS idx_lessons_title ON lessons (title);

        CREATE TABLE IF NOT EXISTS progress (
            lesson_id TEXT PRIMARY KEY
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT
        );

        CREATE TABLE IF NOT EXISTS app_state (
            key TEXT PRIMARY KEY,
            value TEXT
        );

        CREATE TABLE IF NOT EXISTS card_progress (
            card_id TEXT PRIMARY KEY,
            lesson_id TEXT NOT NULL,
            ease REAL NOT NULL DEFAULT 2.5,
            interval_days REAL NOT NULL DEFAULT 0,
            due_at INTEGER NOT NULL,
            last_rating INTEGER
        );
        CREATE INDEX IF NOT EXISTS idx_card_progress_due ON card_progress (due_at);
        "#,
    )
    .map_err(|e| format!("failed to init schema: {e}"))
}

pub fn init_db_conn(conn: &Connection) -> Result<(), String> {
    init_schema_only(conn)?;

    // Seed only on first-ever launch. The `seeded` marker makes an
    // intentionally deleted (empty) library persist across restarts.
    let seeded: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM app_state WHERE key = 'seeded'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if seeded == 0 {
        migrate_or_seed(conn)?;
        conn.execute(
            "INSERT OR REPLACE INTO app_state (key, value) VALUES ('seeded', '1')",
            [],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn init_db() -> Result<(), String> {
    let conn = open_connection()?;
    init_db_conn(&conn)
}

fn migrate_or_seed(conn: &Connection) -> Result<(), String> {
    let state_file = crate::state::state_file_path();
    if state_file.exists() {
        if let Ok(bytes) = fs::read(&state_file) {
            if let Ok(stored) = serde_json::from_slice::<crate::state::StoredState>(&bytes) {
                if !stored.lessons.is_empty() {
                    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
                    for l in &stored.lessons {
                        insert_lesson_tx(&tx, l)?;
                    }
                    for cid in &stored.completed {
                        let _ = tx.execute(
                            "INSERT OR IGNORE INTO progress (lesson_id) VALUES (?)",
                            params![cid],
                        );
                    }
                    save_settings_tx(&tx, &stored.settings)?;
                    if let Some(id) = &stored.current_id {
                        let _ = tx.execute("INSERT OR REPLACE INTO app_state (key, value) VALUES ('current_id', ?)", params![id]);
                    }
                    tx.commit().map_err(|e| e.to_string())?;
                    return Ok(());
                }
            }
        }
    }

    // Seed from embedded lessons.json
    let seed_json = include_str!("../assets/lessons.json");
    if let Ok(seed_lessons) = serde_json::from_str::<Vec<Lesson>>(seed_json) {
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        for l in &seed_lessons {
            insert_lesson_tx(&tx, l)?;
        }
        tx.commit().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn insert_lesson_tx(tx: &Connection, l: &Lesson) -> Result<(), String> {
    let quiz_json = serde_json::to_string(&l.quiz).unwrap_or_default();
    let related_json = l
        .related
        .as_ref()
        .map(|r| serde_json::to_string(r).unwrap_or_default())
        .unwrap_or_default();
    tx.prepare_cached(
        "INSERT OR REPLACE INTO lessons (id, title, summary, body, quiz_json, related_json, from_topic, created_at, domain) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
    ).map_err(|e| e.to_string())?
        .execute(params![
            l.id,
            l.title,
            l.summary,
            l.body,
            quiz_json,
            related_json,
            l.from_topic,
            l.created_at,
            l.domain.as_str(),
        ]
    ).map_err(|e| format!("failed to insert lesson: {e}"))?;
    Ok(())
}

pub fn save_lesson_conn(conn: &Connection, l: &Lesson) -> Result<(), String> {
    insert_lesson_tx(conn, l)
}

pub fn save_lesson(l: &Lesson) -> Result<(), String> {
    let conn = open_connection()?;
    save_lesson_conn(&conn, l)
}

fn lesson_domain(col: Option<String>) -> crate::state::Domain {
    col.as_deref()
        .and_then(crate::state::Domain::from_str_opt)
        .unwrap_or_default()
}

pub fn get_lesson_metas_conn(conn: &Connection) -> Result<Vec<LessonMeta>, String> {
    let mut stmt = conn.prepare_cached("SELECT id, title, summary, from_topic, created_at, domain FROM lessons ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LessonMeta {
                id: row.get(0)?,
                title: row.get(1)?,
                summary: row.get(2)?,
                from_topic: row.get(3)?,
                created_at: row.get(4)?,
                domain: lesson_domain(row.get(5).ok()),
            })
        })
        .map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for meta in rows.flatten() {
        out.push(meta);
    }
    Ok(out)
}

pub fn get_lesson_metas() -> Result<Vec<LessonMeta>, String> {
    let conn = open_connection()?;
    get_lesson_metas_conn(&conn)
}

/// Metas scoped to one learning domain (what the sidebar/explore show).
pub fn get_lesson_metas_for(domain: crate::state::Domain) -> Vec<LessonMeta> {
    match get_lesson_metas() {
        Ok(all) => all.into_iter().filter(|m| m.domain == domain).collect(),
        Err(_) => Vec::new(),
    }
}

pub fn get_lesson_conn(conn: &Connection, id: &str) -> Option<Lesson> {
    let mut stmt = match conn.prepare_cached(
        "SELECT id, title, summary, body, quiz_json, related_json, from_topic, created_at, domain FROM lessons WHERE id = ?"
    ) {
        Ok(s) => s,
        Err(_) => return None,
    };
    stmt.query_row(params![id], |row| {
        let q_str: String = row.get(4).unwrap_or_default();
        let r_str: String = row.get(5).unwrap_or_default();
        let quiz: Vec<Question> = serde_json::from_str(&q_str).unwrap_or_default();
        let related: Option<Vec<serde_json::Value>> = serde_json::from_str(&r_str).ok();
        Ok(Lesson {
            id: row.get(0)?,
            title: row.get(1)?,
            summary: row.get(2)?,
            body: row.get(3)?,
            quiz,
            related,
            from_topic: row.get(6)?,
            created_at: row.get(7)?,
            domain: lesson_domain(row.get(8).ok()),
        })
    })
    .ok()
}

pub fn get_lesson(id: &str) -> Option<Lesson> {
    let conn = open_connection().ok()?;
    get_lesson_conn(&conn, id)
}

pub fn delete_lesson_conn(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM lessons WHERE id = ?", params![id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM progress WHERE lesson_id = ?", params![id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM card_progress WHERE lesson_id = ?", params![id])
        .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM app_state WHERE key = 'current_id' AND value = ?",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_lesson(id: &str) -> Result<(), String> {
    let conn = open_connection()?;
    delete_lesson_conn(&conn, id)
}

pub fn delete_all_lessons_conn(
    conn: &Connection,
    domain: crate::state::Domain,
) -> Result<(), String> {
    // Scoped to one learning domain: the other library survives.
    conn.execute(
        "DELETE FROM card_progress WHERE lesson_id IN (SELECT id FROM lessons WHERE domain = ?)",
        params![domain.as_str()],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM lessons WHERE domain = ?",
        params![domain.as_str()],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM progress WHERE lesson_id NOT IN (SELECT id FROM lessons)",
        [],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM app_state WHERE key = 'current_id' AND value NOT IN (SELECT id FROM lessons)",
        [],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO app_state (key, value) VALUES ('seeded', '1')",
        [],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_all_lessons(domain: crate::state::Domain) -> Result<(), String> {
    let conn = open_connection()?;
    delete_all_lessons_conn(&conn, domain)
}

pub fn get_completed_conn(conn: &Connection) -> Vec<String> {
    let mut out = Vec::new();
    let mut stmt = match conn.prepare_cached("SELECT lesson_id FROM progress") {
        Ok(s) => s,
        Err(_) => return out,
    };
    let rows = match stmt.query_map([], |r| r.get::<_, String>(0)) {
        Ok(r) => r,
        Err(_) => return out,
    };
    for id in rows.flatten() {
        if !id.is_empty() {
            out.push(id);
        }
    }
    out
}

pub fn get_completed() -> Vec<String> {
    match open_connection() {
        Ok(c) => get_completed_conn(&c),
        Err(_) => Vec::new(),
    }
}

pub fn toggle_completed_conn(conn: &Connection, id: &str) -> Result<bool, String> {
    // BEGIN IMMEDIATE acquires the write lock before the read, preventing a
    // two-connection race where both read "not completed" and both insert.
    conn.execute_batch("BEGIN IMMEDIATE")
        .map_err(|e| e.to_string())?;
    let result = (|| -> Result<bool, String> {
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM progress WHERE lesson_id = ?",
                params![id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if exists > 0 {
            conn.execute("DELETE FROM progress WHERE lesson_id = ?", params![id])
                .map_err(|e| e.to_string())?;
            Ok(false)
        } else {
            conn.execute(
                "INSERT OR IGNORE INTO progress (lesson_id) VALUES (?)",
                params![id],
            )
            .map_err(|e| e.to_string())?;
            Ok(true)
        }
    })();
    match result {
        Ok(v) => {
            conn.execute_batch("COMMIT").map_err(|e| e.to_string())?;
            Ok(v)
        }
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK");
            Err(e)
        }
    }
}

pub fn toggle_completed(id: &str) -> Result<bool, String> {
    let conn = open_connection()?;
    toggle_completed_conn(&conn, id)
}

pub fn clear_progress_conn(conn: &Connection) -> Result<(), String> {
    conn.execute("DELETE FROM progress", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn clear_progress() -> Result<(), String> {
    let conn = open_connection()?;
    clear_progress_conn(&conn)
}

pub fn get_current_id() -> Option<String> {
    let conn = open_connection().ok()?;
    conn.query_row(
        "SELECT value FROM app_state WHERE key = 'current_id'",
        [],
        |r| r.get(0),
    )
    .ok()
}

pub fn set_current_id(id: Option<&str>) -> Result<(), String> {
    let conn = open_connection()?;
    if let Some(id_str) = id {
        conn.execute(
            "INSERT OR REPLACE INTO app_state (key, value) VALUES ('current_id', ?)",
            params![id_str],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute("DELETE FROM app_state WHERE key = 'current_id'", [])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn save_settings_tx(tx: &Connection, s: &Settings) -> Result<(), String> {
    let json = serde_json::to_string(s).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('global', ?)",
        params![json],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_settings(s: &Settings) -> Result<(), String> {
    let conn = open_connection()?;
    save_settings_tx(&conn, s)
}

pub fn get_settings_conn(conn: &Connection) -> Settings {
    conn.query_row("SELECT value FROM settings WHERE key = 'global'", [], |r| {
        let v: String = r.get(0)?;
        Ok(serde_json::from_str(&v).unwrap_or_default())
    })
    .unwrap_or_default()
}

pub fn get_settings() -> Settings {
    let conn = match open_connection() {
        Ok(c) => c,
        Err(_) => return Settings::default(),
    };
    get_settings_conn(&conn)
}

pub fn export_all_json_conn(conn: &Connection) -> Result<String, String> {
    let mut stmt = conn.prepare("SELECT id, title, summary, body, quiz_json, related_json, from_topic, created_at, domain FROM lessons ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            let q_str: String = row.get(4).unwrap_or_default();
            let r_str: String = row.get(5).unwrap_or_default();
            let quiz: Vec<Question> = serde_json::from_str(&q_str).unwrap_or_default();
            let related: Option<Vec<serde_json::Value>> = serde_json::from_str(&r_str).ok();
            Ok(Lesson {
                id: row.get(0)?,
                title: row.get(1)?,
                summary: row.get(2)?,
                body: row.get(3)?,
                quiz,
                related,
                from_topic: row.get(6)?,
                created_at: row.get(7)?,
                domain: lesson_domain(row.get(8).ok()),
            })
        })
        .map_err(|e| e.to_string())?;

    let mut lessons = Vec::new();
    for l in rows.flatten() {
        lessons.push(l);
    }
    serde_json::to_string_pretty(&lessons).map_err(|e| e.to_string())
}

pub fn export_all_json() -> Result<String, String> {
    let conn = open_connection()?;
    export_all_json_conn(&conn)
}

/// Import a library backup (the shape produced by export_all_json).
/// Upserts every lesson by id; returns the number of lessons written.
pub fn import_lessons_json(json: &str) -> Result<usize, String> {
    let conn = open_connection()?;
    import_lessons_json_conn(&conn, json)
}

pub fn import_lessons_json_conn(conn: &Connection, json: &str) -> Result<usize, String> {
    let lessons: Vec<Lesson> =
        serde_json::from_str(json).map_err(|e| format!("not a valid library backup: {e}"))?;
    if lessons.is_empty() {
        return Err("backup contains no lessons".to_string());
    }
    let count = lessons.len();
    conn.execute_batch("BEGIN").map_err(|e| e.to_string())?;
    for l in &lessons {
        if let Err(e) = save_lesson_conn(conn, l) {
            let _ = conn.execute_batch("ROLLBACK");
            return Err(e);
        }
    }
    conn.execute_batch("COMMIT").map_err(|e| e.to_string())?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_roundtrip_upsert() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_import_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let db_file = temp_dir.join("import.db");
        let conn = open_connection_at(&db_file).expect("open temp db");
        init_schema_only(&conn).expect("schema");

        // Seed one lesson, then export it as a backup.
        let lesson = Lesson {
            id: "imp-1".into(),
            title: "Imported".into(),
            summary: "s".into(),
            body: "# B".into(),
            quiz: vec![Question {
                q: "Q?".into(),
                options: vec!["a".into(), "b".into()],
                answer: 1,
                explain: "e".into(),
            }],
            related: None,
            from_topic: Some("t".into()),
            created_at: Some(0),
            domain: crate::state::Domain::Embedded,
        };
        save_lesson_conn(&conn, &lesson).unwrap();
        let backup = export_all_json_conn(&conn).unwrap();

        // Fresh db: import the backup twice (idempotent upsert) and verify.
        let conn2 = open_connection_at(&temp_dir.join("import2.db")).expect("open db2");
        init_schema_only(&conn2).expect("schema2");
        assert_eq!(import_lessons_json_conn(&conn2, &backup).unwrap(), 1);
        assert_eq!(import_lessons_json_conn(&conn2, &backup).unwrap(), 1);
        let metas = get_lesson_metas_conn(&conn2).unwrap();
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].title, "Imported");

        // Invalid payloads fail cleanly.
        assert!(import_lessons_json_conn(&conn2, "not json").is_err());
        assert!(import_lessons_json_conn(&conn2, "[]").is_err());
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_db_init_and_metas() {
        // Never the real library: a fresh temp db goes through init (schema + seed) itself.
        let conn = open_connection_at(&std::env::temp_dir().join(format!(
            "embedded_learner_init_{}/init.db",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )))
        .expect("open temp db");
        assert!(init_db_conn(&conn).is_ok());
        let metas = get_lesson_metas_conn(&conn).unwrap();
        assert!(!metas.is_empty(), "metas should not be empty after seed");
        let first = get_lesson_conn(&conn, &metas[0].id);
        assert!(first.is_some());
        assert!(!first.unwrap().body.is_empty());
    }

    #[test]
    fn test_sqlite_wal_mode_and_concurrency() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_wal_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("concurrency.db");

        let conn = open_connection_at(&db_file).expect("should open connection in WAL mode");
        let journal_mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            journal_mode.to_lowercase(),
            "wal",
            "journal_mode should be WAL"
        );

        init_schema_only(&conn).expect("schema init");
        drop(conn);

        let num_writers = 4;
        let lessons_per_writer = 25;
        let num_readers = 8;
        let reads_per_reader = 30;

        let total_threads = num_writers + num_readers;
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(total_threads));
        let mut handles = Vec::new();

        // Spawn writers
        for w in 0..num_writers {
            let b = barrier.clone();
            let db_p = db_file.clone();
            handles.push(std::thread::spawn(move || {
                b.wait();
                let conn = open_connection_at(&db_p).expect("writer conn");
                for i in 0..lessons_per_writer {
                    let id = format!("writer_{w}_lesson_{i}");
                    let lesson = Lesson {
                        domain: crate::state::Domain::Embedded,
                        id: id.clone(),
                        title: format!("Concurrent Title {w}-{i}"),
                        summary: format!("Summary {w}-{i}"),
                        body: format!("# Body for {w}-{i}\nContent line."),
                        from_topic: Some("Concurrency".to_string()),
                        quiz: vec![],
                        related: None,
                        created_at: Some(1700000000 + (w * 100 + i) as i64),
                    };
                    save_lesson_conn(&conn, &lesson).expect("writer save");
                    if i % 2 == 0 {
                        let _ = toggle_completed_conn(&conn, &id);
                    }
                }
            }));
        }

        // Spawn readers
        for _ in 0..num_readers {
            let b = barrier.clone();
            let db_p = db_file.clone();
            handles.push(std::thread::spawn(move || {
                b.wait();
                let conn = open_connection_at(&db_p).expect("reader conn");
                for _ in 0..reads_per_reader {
                    let metas = get_lesson_metas_conn(&conn).expect("reader metas");
                    let _ = get_completed_conn(&conn);
                    if let Some(first) = metas.first() {
                        let _ = get_lesson_conn(&conn, &first.id);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }));
        }

        for h in handles {
            h.join().expect("thread panicked under concurrent load");
        }

        // Verification
        let verify_conn = open_connection_at(&db_file).expect("verify conn");
        let metas = get_lesson_metas_conn(&verify_conn).expect("verify metas");
        assert_eq!(
            metas.len(),
            num_writers * lessons_per_writer,
            "all written lessons must exist"
        );
        let completed = get_completed_conn(&verify_conn);
        assert_eq!(
            completed.len(),
            num_writers * 13,
            "completed count must match alternating toggles"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_special_characters_and_sql_injection() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_spec_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("spec_chars.db");

        let conn = open_connection_at(&db_file).expect("open connection");
        init_schema_only(&conn).expect("init schema");

        let test_cases = vec![
            (
                "id_sql_inject'; DROP TABLE lessons; --",
                "Lesson SQL Inj Title: ' OR '1'='1' --",
                "Summary with quotes: \"double\" and 'single' and `ticks`",
                "# Body\n\n```c\nchar* s = \"quotes \\\" escaped\";\n```\nGotchas: ; -- // /* */",
            ),
            (
                "id_null_byte_test\0_in_middle",
                "Title with null \0 byte",
                "Summary null \0 byte",
                "Body containing \0 null byte inside markdown text \0 end",
            ),
            (
                "id_unicode_emoji_⚡_🦀",
                "STM32 Interrupts: ⚡ 100% Rust 🦀 & C++ \u{1F525}",
                "Unicode: 中文 العربية עברית Русский 🎯",
                "# Full Unicode Spectrum\n\nUTF-8: \u{26A1}\u{1F980}\u{1F4D6}",
            ),
            (
                "../../../../etc/passwd",
                "Path Traversal in ID & Title: C:\\Windows\\System32\\cmd.exe",
                "Dashes: -- and em-dash — and en-dash –",
                "Semicolons: ;;;; SELECT * FROM settings; --",
            ),
            (
                "id_newlines_and_tabs",
                "Title with\nNewline and\rCarriage and\tTab",
                "Summary\r\nCRLF\x0Bvertical",
                "# Markdown with whitespace\n\tTabbed\r\nWindows style CRLF\nDone.",
            ),
        ];

        for (id, title, summary, body) in &test_cases {
            let lesson = Lesson {
                domain: crate::state::Domain::Embedded,
                id: id.to_string(),
                title: title.to_string(),
                summary: summary.to_string(),
                body: body.to_string(),
                from_topic: Some("SpecialChars".to_string()),
                quiz: vec![Question {
                    q: "What about 'quotes' and ;?".to_string(),
                    options: vec!["A's".to_string(), "B\"s".to_string(), "C;--".to_string()],
                    answer: 1,
                    explain: "Quotes 'work' properly;".to_string(),
                }],
                related: None,
                created_at: Some(1700000000),
            };

            save_lesson_conn(&conn, &lesson)
                .expect("saving lesson with special characters must succeed");
            let retrieved = get_lesson_conn(&conn, id)
                .expect("retrieving lesson by exact special-character ID must succeed");
            assert_eq!(&retrieved.id, id);
            assert_eq!(&retrieved.title, title);
            assert_eq!(&retrieved.summary, summary);
            assert_eq!(&retrieved.body, body);
            assert_eq!(retrieved.quiz.len(), 1);
            assert_eq!(retrieved.quiz[0].options[0], "A's");

            // Verify toggle_completed with special character ID
            let toggled = toggle_completed_conn(&conn, id).expect("toggle with special characters");
            assert!(toggled);
            let comp = get_completed_conn(&conn);
            assert!(comp.contains(&id.to_string()));
            let toggled_back = toggle_completed_conn(&conn, id).expect("toggle back");
            assert!(!toggled_back);
        }

        // Test huge 100,000 character payload
        let huge_body = "STM32 Register Config Line: 0x40021000 |= (1 << 5);\n".repeat(2000);
        let huge_lesson = Lesson {
            domain: crate::state::Domain::Embedded,
            id: "huge_payload_lesson".to_string(),
            title: "Huge Payload Test".to_string(),
            summary: "100KB body test".to_string(),
            body: huge_body.clone(),
            from_topic: Some("Stress".to_string()),
            quiz: vec![],
            related: None,
            created_at: Some(1700000001),
        };
        save_lesson_conn(&conn, &huge_lesson).expect("huge payload save");
        let fetched_huge =
            get_lesson_conn(&conn, "huge_payload_lesson").expect("huge payload fetch");
        assert_eq!(fetched_huge.body.len(), huge_body.len());

        // Verify table integrity: table was NOT dropped by injection payloads
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM lessons", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            count,
            (test_cases.len() + 1) as i64,
            "table structure must remain fully intact"
        );

        // Test search query edge cases with wildcards (%, _, [, ])
        let mut stmt = conn
            .prepare("SELECT COUNT(*) FROM lessons WHERE title LIKE ? ESCAPE '\\'")
            .unwrap();
        let wildcards = vec!["%", "_", "%%", "%_%", "\\", "'; DROP TABLE lessons; --"];
        for pat in wildcards {
            let res: Result<i64, _> = stmt.query_row(params![format!("%{}%", pat)], |r| r.get(0));
            assert!(res.is_ok(), "query with wildcard {pat} must not fail");
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_benchmark_500_lessons_and_metadata_query() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_bench_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("benchmark.db");

        let conn = open_connection_at(&db_file).expect("open connection");
        init_schema_only(&conn).expect("init schema");

        let total_lessons = 500;
        let mut lessons = Vec::with_capacity(total_lessons);
        for i in 0..total_lessons {
            lessons.push(Lesson {
                domain: crate::state::Domain::Embedded,
                id: format!("bench_lesson_{i:04}"),
                title: format!("Microcontroller Peripheral #{i}: UART/SPI/I2C/DMA Hardware Interfacing"),
                summary: format!("Comprehensive architectural notes and timing diagrams for peripheral #{i}."),
                body: format!(
                    "# Peripheral {i} Architecture\n\n\
                     ## Memory Map\n\
                     Base Address: `0x4000_{i:04}`\n\n\
                     ```c\n\
                     volatile uint32_t* CR1 = (uint32_t*)(0x40000000 + {i} * 0x400);\n\
                     *CR1 |= (1 << 0); // Enable peripheral\n\
                     ```\n\n\
                     ### Timing Gotchas\n\
                     Ensure APB bus clock gating is enabled before register access.\n"
                ),
                from_topic: Some(format!("Hardware Topic {}", i % 20)),
                quiz: vec![
                    Question {
                        q: format!("What is the base offset for peripheral {i}?"),
                        options: vec!["0x00".into(), "0x400".into(), "0x1000".into(), "0x20".into()],
                        answer: 1,
                        explain: "Peripherals on this bus are spaced at 0x400 intervals.".into(),
                    }
                ],
                related: Some(vec![
                    serde_json::json!({ "topic": format!("DMA Controller for Peripheral {i}"), "pct": 90 }),
                    serde_json::json!({ "topic": format!("Interrupt Routing {i}"), "pct": 80 }),
                ]),
                created_at: Some(1700000000 + i as i64),
            });
        }

        // Benchmark A: Batch Insert 500 Lessons in a single transaction
        let start_batch = std::time::Instant::now();
        let tx = conn.unchecked_transaction().expect("unchecked_transaction");
        for l in &lessons {
            insert_lesson_tx(&tx, l).expect("batch insert lesson");
        }
        tx.commit().expect("tx commit");
        let batch_duration = start_batch.elapsed();
        let batch_ms = batch_duration.as_secs_f64() * 1000.0;
        let batch_throughput = total_lessons as f64 / batch_duration.as_secs_f64();

        // Benchmark B: Query metadata for 500 lessons
        let start_meta = std::time::Instant::now();
        let metas = get_lesson_metas_conn(&conn).expect("get_lesson_metas_conn");
        let meta_duration = start_meta.elapsed();
        let meta_ms = meta_duration.as_secs_f64() * 1000.0;
        assert_eq!(
            metas.len(),
            total_lessons,
            "all 500 lesson metas must be retrieved"
        );

        // Benchmark C: Point-lookup 100 random lessons
        let start_lookups = std::time::Instant::now();
        for i in (0..total_lessons).step_by(5) {
            let l = get_lesson_conn(&conn, &format!("bench_lesson_{i:04}")).expect("lesson lookup");
            assert_eq!(l.quiz.len(), 1);
            assert!(l.related.is_some());
        }
        let lookup_duration = start_lookups.elapsed();
        let lookup_ms = lookup_duration.as_secs_f64() * 1000.0;

        // Benchmark D: 50 unbatched individual inserts (each committing individually)
        let start_individual = std::time::Instant::now();
        for i in 0..50 {
            let ind_lesson = Lesson {
                domain: crate::state::Domain::Embedded,
                id: format!("ind_lesson_{i:04}"),
                title: format!("Individual Insert {i}"),
                summary: "Testing individual commit latency".into(),
                body: "Short body".into(),
                from_topic: None,
                quiz: vec![],
                related: None,
                created_at: Some(1710000000 + i as i64),
            };
            save_lesson_conn(&conn, &ind_lesson).expect("individual save");
        }
        let individual_duration = start_individual.elapsed();
        let ind_ms = individual_duration.as_secs_f64() * 1000.0;
        let ind_avg_ms = ind_ms / 50.0;

        println!(
            "\n=== STORAGE BENCHMARK REPORT ===\n\
             - 500 Lessons Batch Insert (1 TX): {:.2} ms ({:.0} lessons/sec)\n\
             - 500 Lessons Meta Query: {:.2} ms ({:.3} ms per meta row)\n\
             - 100 Random Point-Lookups: {:.2} ms ({:.3} ms/lookup)\n\
             - 50 Unbatched Individual Inserts: {:.2} ms ({:.2} ms/commit)\n\
             ================================",
            batch_ms,
            batch_throughput,
            meta_ms,
            meta_ms / total_lessons as f64,
            lookup_ms,
            lookup_ms / 100.0,
            ind_ms,
            ind_avg_ms
        );

        // Sanity thresholds
        assert!(batch_ms < 5000.0, "500 batch inserts must take < 5000ms");
        assert!(meta_ms < 200.0, "500 meta queries must take < 200ms");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_crud_consistency_and_lifecycle() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_crud_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("crud.db");

        let conn = open_connection_at(&db_file).expect("open connection");
        init_schema_only(&conn).expect("init schema");

        // 1. save_lesson & UPSERT consistency
        let l1 = Lesson {
            domain: crate::state::Domain::Embedded,
            id: "lesson_crud_test".to_string(),
            title: "Original Title".to_string(),
            summary: "Original Summary".to_string(),
            body: "# Original Body".to_string(),
            from_topic: Some("Topic1".to_string()),
            quiz: vec![],
            related: None,
            created_at: Some(100),
        };
        save_lesson_conn(&conn, &l1).expect("initial save");
        let fetched1 = get_lesson_conn(&conn, "lesson_crud_test").expect("fetched 1");
        assert_eq!(fetched1.title, "Original Title");

        let l1_updated = Lesson {
            domain: crate::state::Domain::Embedded,
            id: "lesson_crud_test".to_string(),
            title: "Updated Title".to_string(),
            summary: "Updated Summary".to_string(),
            body: "# Updated Body".to_string(),
            from_topic: Some("Topic1".to_string()),
            quiz: vec![],
            related: None,
            created_at: Some(100),
        };
        save_lesson_conn(&conn, &l1_updated).expect("upsert save");
        let fetched_up = get_lesson_conn(&conn, "lesson_crud_test").expect("fetched updated");
        assert_eq!(fetched_up.title, "Updated Title");
        assert_eq!(fetched_up.body, "# Updated Body");

        // 2. toggle_completed consistency
        assert_eq!(get_completed_conn(&conn).len(), 0);
        let toggled_on = toggle_completed_conn(&conn, "lesson_crud_test").expect("toggle on");
        assert!(toggled_on);
        assert_eq!(
            get_completed_conn(&conn),
            vec!["lesson_crud_test".to_string()]
        );

        let toggled_off = toggle_completed_conn(&conn, "lesson_crud_test").expect("toggle off");
        assert!(!toggled_off);
        assert_eq!(get_completed_conn(&conn).len(), 0);

        // Toggle back on for delete test
        let _ = toggle_completed_conn(&conn, "lesson_crud_test");
        assert_eq!(get_completed_conn(&conn).len(), 1);

        // 3. delete_lesson consistency: removes lesson AND progress entry
        delete_lesson_conn(&conn, "lesson_crud_test").expect("delete_lesson");
        assert!(
            get_lesson_conn(&conn, "lesson_crud_test").is_none(),
            "lesson must be deleted"
        );
        assert_eq!(
            get_completed_conn(&conn).len(),
            0,
            "progress for deleted lesson must be deleted"
        );

        // Deleting non-existent lesson is a no-op that succeeds
        assert!(delete_lesson_conn(&conn, "non_existent_lesson").is_ok());

        // 4. delete_all_lessons consistency
        for i in 0..10 {
            let l = Lesson {
                domain: crate::state::Domain::Embedded,
                id: format!("bulk_{i}"),
                title: format!("Bulk Lesson {i}"),
                summary: "Bulk summary".to_string(),
                body: "Bulk body".to_string(),
                from_topic: None,
                quiz: vec![],
                related: None,
                created_at: Some(200 + i),
            };
            save_lesson_conn(&conn, &l).expect("bulk save");
            if i % 3 == 0 {
                let _ = toggle_completed_conn(&conn, &format!("bulk_{i}"));
            }
        }
        conn.execute(
            "INSERT OR REPLACE INTO app_state (key, value) VALUES ('current_id', 'bulk_3')",
            [],
        )
        .expect("set app_state");

        assert_eq!(get_lesson_metas_conn(&conn).unwrap().len(), 10);
        assert_eq!(get_completed_conn(&conn).len(), 4); // 0, 3, 6, 9

        delete_all_lessons_conn(&conn, crate::state::Domain::Embedded).expect("delete_all_lessons");
        assert_eq!(
            get_lesson_metas_conn(&conn).unwrap().len(),
            0,
            "all lessons must be wiped"
        );
        assert_eq!(
            get_completed_conn(&conn).len(),
            0,
            "all progress must be wiped"
        );
        let curr: Option<String> = conn
            .query_row(
                "SELECT value FROM app_state WHERE key = 'current_id'",
                [],
                |r| r.get(0),
            )
            .ok();
        assert!(curr.is_none(), "current_id must be wiped from app_state");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_font_selection_persistence_all_variants() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_font_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("font_test.db");
        let conn = open_connection_at(&db_file).unwrap();
        let _ = conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT)",
            [],
        );

        let fonts = ["inter", "atkinson", "system", "serif"];
        for font_name in fonts {
            let s = Settings {
                font: font_name.to_string(),
                ..Default::default()
            };
            assert!(save_settings_tx(&conn, &s).is_ok());
            let loaded = get_settings_conn(&conn);
            assert_eq!(
                loaded.font, font_name,
                "Font {} failed to persist across simulated restart",
                font_name
            );
        }
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_provider_switching_persistence() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_prov_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("prov_test.db");
        let conn = open_connection_at(&db_file).unwrap();
        let _ = conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT)",
            [],
        );

        // 1. Initial default is Antigravity
        let def = get_settings_conn(&conn);
        assert_eq!(def.provider, "antigravity");

        // 2. Switch to OpenAI-compatible proxy
        let proxy_settings = Settings {
            provider: "openai".to_string(),
            base_url: "http://127.0.0.1:8317".to_string(),
            api_key: "sk-proxy-test-key".to_string(),
            model: "gemini-4-hydrogen".to_string(),
            ..Default::default()
        };
        assert!(save_settings_tx(&conn, &proxy_settings).is_ok());

        let reloaded = get_settings_conn(&conn);
        assert_eq!(reloaded.provider, "openai");
        assert_eq!(reloaded.base_url, "http://127.0.0.1:8317");
        assert_eq!(reloaded.api_key, "sk-proxy-test-key");
        assert_eq!(reloaded.model, "gemini-4-hydrogen");

        // 3. Switch back to Antigravity with custom ag_model & GCP project
        let mut ag_settings = reloaded;
        ag_settings.provider = "antigravity".to_string();
        ag_settings.ag_model = "gemini-3.8-flash-high".to_string();
        ag_settings.gcp_project = "embedded-learning-proj".to_string();
        assert!(save_settings_tx(&conn, &ag_settings).is_ok());

        let reloaded_ag = get_settings_conn(&conn);
        assert_eq!(reloaded_ag.provider, "antigravity");
        assert_eq!(reloaded_ag.ag_model, "gemini-3.8-flash-high");
        assert_eq!(reloaded_ag.gcp_project, "embedded-learning-proj");
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_domain_scoping_and_migration() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_dom_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("domain_test.db");
        let conn = open_connection_at(&db_file).unwrap();
        // Legacy schema (no domain column): migration must add it and default rows to Embedded.
        let _ = conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS lessons (id TEXT PRIMARY KEY, title TEXT NOT NULL, summary TEXT, body TEXT NOT NULL, quiz_json TEXT, related_json TEXT, from_topic TEXT, created_at INTEGER);"
        );
        init_schema_only(&conn).unwrap();
        let legacy = Lesson {
            domain: crate::state::Domain::Embedded,
            id: "legacy-1".to_string(),
            title: "Legacy Lesson".to_string(),
            summary: "S".to_string(),
            body: "B".to_string(),
            from_topic: None,
            quiz: vec![],
            related: None,
            created_at: Some(1),
        };
        save_lesson_conn(&conn, &legacy).unwrap();
        let metas = get_lesson_metas_conn(&conn).unwrap();
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].domain, crate::state::Domain::Embedded);

        // A systems-design lesson lands in its own scope.
        let mut sd = legacy.clone();
        sd.id = "sd-1".to_string();
        sd.domain = crate::state::Domain::SystemsDesign;
        save_lesson_conn(&conn, &sd).unwrap();
        let count_in = |d| {
            get_lesson_metas_conn(&conn)
                .unwrap()
                .into_iter()
                .filter(|m| m.domain == d)
                .count()
        };
        assert_eq!(count_in(crate::state::Domain::Embedded), 1);
        assert_eq!(count_in(crate::state::Domain::SystemsDesign), 1);

        // delete_all is domain-scoped: embedded dies, systems design survives.
        delete_all_lessons_conn(&conn, crate::state::Domain::Embedded).unwrap();
        assert_eq!(count_in(crate::state::Domain::Embedded), 0);
        assert_eq!(count_in(crate::state::Domain::SystemsDesign), 1);
        let _ = std::fs::remove_file(&db_file);
    }

    #[test]
    fn test_two_stage_delete_safety_simulation() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_del_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("delete_test.db");
        let conn = open_connection_at(&db_file).unwrap();
        let _ = conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS lessons (id TEXT PRIMARY KEY, title TEXT NOT NULL, summary TEXT, body TEXT NOT NULL, quiz_json TEXT, related_json TEXT, from_topic TEXT, created_at INTEGER);
             CREATE TABLE IF NOT EXISTS progress (lesson_id TEXT PRIMARY KEY);
             CREATE TABLE IF NOT EXISTS app_state (key TEXT PRIMARY KEY, value TEXT);"
        );
        // Simulates a pre-domain DB: run the real migration to add the domain column.
        init_schema_only(&conn).unwrap();

        let sample = Lesson {
            domain: crate::state::Domain::Embedded,
            id: "test-del-safe-1".to_string(),
            title: "Test Delete Title".to_string(),
            summary: "Summary".to_string(),
            body: "Body".to_string(),
            from_topic: None,
            quiz: vec![],
            related: None,
            created_at: Some(1720000000),
        };
        save_lesson_conn(&conn, &sample).unwrap();
        conn.execute(
            "INSERT INTO progress (lesson_id) VALUES ('test-del-safe-1')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO app_state (key, value) VALUES ('current_id', 'test-del-safe-1')",
            [],
        )
        .unwrap();

        // Stage 1: armed = false -> click arms it.
        let mut armed = false;
        if !armed {
            armed = true;
        }
        assert!(armed);
        // Data is not touched!
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM lessons", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1, "Lessons must not be touched on stage 1 arming");
        let progress_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM progress", [], |r| r.get(0))
            .unwrap();
        assert_eq!(progress_count, 1);

        // Stage 2: armed = true -> second click triggers deletion.
        if armed {
            armed = false;
            delete_all_lessons_conn(&conn, crate::state::Domain::Embedded).unwrap();
        }
        assert!(!armed);
        let final_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM lessons", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            final_count, 0,
            "Lessons must be wiped after stage 2 confirmation"
        );
        let final_prog: i64 = conn
            .query_row("SELECT COUNT(*) FROM progress", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            final_prog, 0,
            "Progress must be wiped after stage 2 confirmation"
        );
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_export_library_json_structure_and_validity() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_exp_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("export_test.db");
        let conn = open_connection_at(&db_file).unwrap();
        let _ = conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS lessons (id TEXT PRIMARY KEY, title TEXT NOT NULL, summary TEXT, body TEXT NOT NULL, quiz_json TEXT, related_json TEXT, from_topic TEXT, created_at INTEGER);"
        );
        // Simulates a pre-domain DB: run the real migration to add the domain column.
        init_schema_only(&conn).unwrap();

        let l1 = Lesson {
            domain: crate::state::Domain::Embedded,
            id: "les-uart-1".to_string(),
            title: "UART Hardware Protocol".to_string(),
            summary: "Asynchronous serial communication".to_string(),
            body:
                "# UART Protocol\n\nBaud rates and start/stop bits: $T_{bit} = 1 / \\text{baud}$."
                    .to_string(),
            from_topic: Some("UART".to_string()),
            quiz: vec![Question {
                q: "What is the standard idle line state in UART?".to_string(),
                options: vec!["Logic High (1)".to_string(), "Logic Low (0)".to_string()],
                answer: 0,
                explain: "UART idles at high logic level.".to_string(),
            }],
            related: Some(vec![
                serde_json::json!({"id": "les-spi-1", "title": "SPI Bus"}),
            ]),
            created_at: Some(1729000000123),
        };
        save_lesson_conn(&conn, &l1).unwrap();

        let json_output = export_all_json_conn(&conn).expect("export should succeed");
        let parsed: Vec<Lesson> = serde_json::from_str(&json_output).expect("valid Vec<Lesson>");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].id, "les-uart-1");
        assert_eq!(parsed[0].title, "UART Hardware Protocol");
        assert_eq!(parsed[0].quiz.len(), 1);
        assert_eq!(parsed[0].quiz[0].answer, 0);
        assert_eq!(parsed[0].quiz[0].explain, "UART idles at high logic level.");
        assert_eq!(parsed[0].created_at, Some(1729000000123));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_clear_progress_persistence() {
        let temp_dir = std::env::temp_dir().join(format!(
            "embedded_learner_prog_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db_file = temp_dir.join("prog_test.db");
        let conn = open_connection_at(&db_file).unwrap();
        let _ = conn.execute(
            "CREATE TABLE IF NOT EXISTS progress (lesson_id TEXT PRIMARY KEY)",
            [],
        );
        conn.execute(
            "INSERT INTO progress (lesson_id) VALUES ('les-1'), ('les-2')",
            [],
        )
        .unwrap();
        assert_eq!(get_completed_conn(&conn).len(), 2);

        clear_progress_conn(&conn).unwrap();
        assert!(get_completed_conn(&conn).is_empty());
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}

#[cfg(test)]
mod empty_library_tests {
    use super::*;

    /// Regression: deleting all lessons must persist an EMPTY library across
    /// restarts — init_db must not re-seed from lessons.json / state.json.
    #[test]
    fn test_empty_library_survives_restart() {
        let temp_dir = std::env::temp_dir().join(format!("esl_empty_lib_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let db_file = temp_dir.join("library.db");

        // First launch: seeds and marks itself seeded
        {
            let conn = open_connection_at(&db_file).unwrap();
            init_db_conn(&conn).unwrap();
            assert!(
                !get_lesson_metas_conn(&conn).unwrap().is_empty(),
                "first launch must seed"
            );
        }

        // User deletes everything (UI path)
        {
            let conn = open_connection_at(&db_file).unwrap();
            delete_all_lessons_conn(&conn, crate::state::Domain::Embedded).unwrap();
            assert!(get_lesson_metas_conn(&conn).unwrap().is_empty());
        }

        // "Restart": init_db again — must NOT re-seed
        {
            let conn = open_connection_at(&db_file).unwrap();
            init_db_conn(&conn).unwrap();
            assert!(
                get_lesson_metas_conn(&conn).unwrap().is_empty(),
                "intentionally empty library was re-seeded on restart"
            );
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    /// Fresh install (no db at all) still seeds, and re-seeding is a one-time event.
    #[test]
    fn test_fresh_install_seeds_once() {
        let temp_dir = std::env::temp_dir().join(format!("esl_fresh_seed_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let db_file = temp_dir.join("library.db");

        let conn = open_connection_at(&db_file).unwrap();
        init_db_conn(&conn).unwrap();
        let seeded_marker: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM app_state WHERE key = 'seeded'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        assert_eq!(
            seeded_marker, 1,
            "seeded marker must be set after first launch"
        );
        assert!(!get_lesson_metas_conn(&conn).unwrap().is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}

/// Spaced-repetition card scheduling (SM-2 lite).
pub mod srs {
    use super::*;
    use crate::state::Question;

    #[derive(Debug, Clone)]
    pub struct DueCard {
        pub card_id: String,
        pub lesson_id: String,
        pub lesson_title: String,
        pub question: Question,
    }

    fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    /// Rates a card and reschedules it. SM-2 lite:
    /// Again → 10 min, ease −0.2 · Hard → ×1.2, ease −0.15 ·
    /// Good → ×ease (new: 1 day) · Easy → ×ease×1.3 (new: 3 days), ease +0.15
    pub fn rate_card(card_id: &str, lesson_id: &str, quality: u8) -> Result<(), String> {
        let conn = open_connection()?;
        let (ease, interval): (f64, f64) = conn
            .query_row(
                "SELECT ease, interval_days FROM card_progress WHERE card_id = ?",
                params![card_id],
                |r| Ok((r.get::<_, f64>(0)?, r.get::<_, f64>(1)?)),
            )
            .unwrap_or((2.5, 0.0));

        let (new_ease, new_interval) = match quality {
            0 => ((ease - 0.2).max(1.3), 0.0), // ~10 min
            1 => ((ease - 0.15).max(1.3), (interval * 1.2).max(0.5)), // 12 h min
            2 => {
                let e = ease;
                let iv = if interval <= 0.0 { 1.0 } else { interval * e };
                (e, iv)
            }
            _ => {
                let e = (ease + 0.15).min(3.0);
                let iv = if interval <= 0.0 {
                    3.0
                } else {
                    interval * e * 1.3
                };
                (e, iv)
            }
        };

        let due_at = if new_interval <= 0.0 {
            now() + 600
        } else {
            now() + (new_interval * 86400.0) as i64
        };

        conn.execute(
            "INSERT INTO card_progress (card_id, lesson_id, ease, interval_days, due_at, last_rating) \
             VALUES (?, ?, ?, ?, ?, ?) \
             ON CONFLICT(card_id) DO UPDATE SET ease = ?, interval_days = ?, due_at = ?, last_rating = ?",
            params![card_id, lesson_id, new_ease, new_interval, due_at, quality,
                    new_ease, new_interval, due_at, quality],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// All cards whose due time has passed, joined with lesson titles and questions.
    pub fn due_cards(limit: usize) -> Vec<DueCard> {
        let conn = match open_connection() {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };
        let mut stmt = match conn.prepare(
            "SELECT cp.card_id, cp.lesson_id, l.title, l.quiz_json
             FROM card_progress cp
             JOIN lessons l ON l.id = cp.lesson_id
             WHERE cp.due_at <= ?
             ORDER BY cp.due_at ASC
             LIMIT ?",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = match stmt.query_map(params![now(), limit as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        }) {
            Ok(r) => r,
            Err(_) => return Vec::new(),
        };

        let mut out = Vec::new();
        for row in rows.flatten() {
            let (card_id, lesson_id, lesson_title, quiz_json) = row;
            let idx: usize = card_id
                .rsplit('#')
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            if let Ok(quiz) = serde_json::from_str::<Vec<Question>>(&quiz_json) {
                if let Some(q) = quiz.get(idx) {
                    out.push(DueCard {
                        card_id,
                        lesson_id,
                        lesson_title,
                        question: q.clone(),
                    });
                }
            }
        }
        out
    }

    /// Number of cards due right now (live lessons only — matches due_cards).
    pub fn due_count() -> usize {
        let conn = match open_connection() {
            Ok(c) => c,
            Err(_) => return 0,
        };
        conn.query_row(
            "SELECT COUNT(*) FROM card_progress cp JOIN lessons l ON l.id = cp.lesson_id WHERE cp.due_at <= ?",
            params![now()],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0) as usize
    }
}
