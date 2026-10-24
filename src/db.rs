//! SQLite-backed persistent storage for scalable lesson management.
//! Keeps memory usage constant (O(1)) regardless of whether there are 15 or 10,000 lessons.

use crate::state::{Lesson, LessonMeta, Question, Settings};
use rusqlite::{params, Connection};
use std::fs;
use std::path::PathBuf;

pub fn db_path() -> PathBuf {
    crate::state::app_data_dir().join("embedded_learner.db")
}

pub fn open_connection() -> Result<Connection, String> {
    let path = db_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(&path).map_err(|e| format!("failed to open sqlite db: {e}"))?;
    // Enable Write-Ahead Logging (WAL) for concurrent read performance and fast disk writes
    conn.pragma_update(None, "journal_mode", "WAL").map_err(|e| e.to_string())?;
    conn.pragma_update(None, "synchronous", "NORMAL").map_err(|e| e.to_string())?;
    conn.busy_timeout(std::time::Duration::from_millis(1000)).map_err(|e| e.to_string())?;
    Ok(conn)
}

pub fn init_db() -> Result<(), String> {
    let conn = open_connection()?;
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
            created_at INTEGER
        );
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
        "#
    ).map_err(|e| format!("failed to init schema: {e}"))?;

    // Auto-migrate from state.json if database is currently empty
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM lessons", [], |r| r.get(0)).unwrap_or(0);
    if count == 0 {
        migrate_or_seed(&conn)?;
    }
    Ok(())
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
                        let _ = tx.execute("INSERT OR IGNORE INTO progress (lesson_id) VALUES (?)", params![cid]);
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
    let related_json = l.related.as_ref().map(|r| serde_json::to_string(r).unwrap_or_default()).unwrap_or_default();
    tx.execute(
        "INSERT OR REPLACE INTO lessons (id, title, summary, body, quiz_json, related_json, from_topic, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            l.id,
            l.title,
            l.summary,
            l.body,
            quiz_json,
            related_json,
            l.from_topic,
            l.created_at
        ]
    ).map_err(|e| format!("failed to insert lesson: {e}"))?;
    Ok(())
}

pub fn save_lesson(l: &Lesson) -> Result<(), String> {
    let conn = open_connection()?;
    insert_lesson_tx(&conn, l)
}

pub fn get_lesson_metas() -> Result<Vec<LessonMeta>, String> {
    let conn = open_connection()?;
    let mut stmt = conn.prepare("SELECT id, title, summary, from_topic, created_at FROM lessons ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |row| {
        Ok(LessonMeta {
            id: row.get(0)?,
            title: row.get(1)?,
            summary: row.get(2)?,
            from_topic: row.get(3)?,
            created_at: row.get(4)?,
        })
    }).map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for r in rows {
        if let Ok(meta) = r {
            out.push(meta);
        }
    }
    Ok(out)
}

pub fn get_lesson(id: &str) -> Option<Lesson> {
    let conn = open_connection().ok()?;
    conn.query_row(
        "SELECT id, title, summary, body, quiz_json, related_json, from_topic, created_at FROM lessons WHERE id = ?",
        params![id],
        |row| {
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
            })
        }
    ).ok()
}

pub fn delete_lesson(id: &str) -> Result<(), String> {
    let conn = open_connection()?;
    conn.execute("DELETE FROM lessons WHERE id = ?", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM progress WHERE lesson_id = ?", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_all_lessons() -> Result<(), String> {
    let conn = open_connection()?;
    conn.execute_batch(
        "DELETE FROM lessons; DELETE FROM progress; DELETE FROM app_state WHERE key = 'current_id';"
    ).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_completed() -> Vec<String> {
    let mut out = Vec::new();
    let conn = match open_connection() {
        Ok(c) => c,
        Err(_) => return out,
    };
    let mut stmt = match conn.prepare("SELECT lesson_id FROM progress") {
        Ok(s) => s,
        Err(_) => return out,
    };
    let rows = match stmt.query_map([], |r| r.get::<_, String>(0)) {
        Ok(r) => r,
        Err(_) => return out,
    };
    for r in rows {
        if let Ok(id) = r {
            if !id.is_empty() {
                out.push(id);
            }
        }
    }
    out
}

pub fn toggle_completed(id: &str) -> Result<bool, String> {
    let conn = open_connection()?;
    let exists: i64 = conn.query_row("SELECT COUNT(*) FROM progress WHERE lesson_id = ?", params![id], |r| r.get(0)).unwrap_or(0);
    if exists > 0 {
        conn.execute("DELETE FROM progress WHERE lesson_id = ?", params![id]).map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        conn.execute("INSERT OR IGNORE INTO progress (lesson_id) VALUES (?)", params![id]).map_err(|e| e.to_string())?;
        Ok(true)
    }
}

pub fn get_current_id() -> Option<String> {
    let conn = open_connection().ok()?;
    conn.query_row("SELECT value FROM app_state WHERE key = 'current_id'", [], |r| r.get(0)).ok()
}

pub fn set_current_id(id: Option<&str>) -> Result<(), String> {
    let conn = open_connection()?;
    if let Some(id_str) = id {
        conn.execute("INSERT OR REPLACE INTO app_state (key, value) VALUES ('current_id', ?)", params![id_str]).map_err(|e| e.to_string())?;
    } else {
        conn.execute("DELETE FROM app_state WHERE key = 'current_id'", []).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn save_settings_tx(tx: &Connection, s: &Settings) -> Result<(), String> {
    let json = serde_json::to_string(s).map_err(|e| e.to_string())?;
    tx.execute("INSERT OR REPLACE INTO settings (key, value) VALUES ('global', ?)", params![json])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_settings(s: &Settings) -> Result<(), String> {
    let conn = open_connection()?;
    save_settings_tx(&conn, s)
}

pub fn get_settings() -> Settings {
    let conn = match open_connection() {
        Ok(c) => c,
        Err(_) => return Settings::default(),
    };
    conn.query_row("SELECT value FROM settings WHERE key = 'global'", [], |r| {
        let v: String = r.get(0)?;
        Ok(serde_json::from_str(&v).unwrap_or_default())
    }).unwrap_or_default()
}

pub fn export_all_json() -> Result<String, String> {
    let conn = open_connection()?;
    let mut stmt = conn.prepare("SELECT id, title, summary, body, quiz_json, related_json, from_topic, created_at FROM lessons ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |row| {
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
        })
    }).map_err(|e| e.to_string())?;

    let mut lessons = Vec::new();
    for r in rows {
        if let Ok(l) = r {
            lessons.push(l);
        }
    }
    serde_json::to_string_pretty(&lessons).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_init_and_metas() {
        assert!(init_db().is_ok());
        let metas = get_lesson_metas().unwrap();
        assert!(!metas.is_empty(), "metas should not be empty after seed");
        let first = get_lesson(&metas[0].id);
        assert!(first.is_some());
        assert!(!first.unwrap().body.is_empty());
    }
}
