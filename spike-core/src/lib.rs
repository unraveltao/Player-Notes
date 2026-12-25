pub mod store;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub ok: bool,
    pub app: String,
    pub component: String,
    pub version: String,
    pub sqlite: String,
}

const SCHEMA: &str = "
CREATE TABLE player (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);
CREATE TABLE note (
    id INTEGER PRIMARY KEY,
    player_id INTEGER NOT NULL REFERENCES player(id) ON DELETE CASCADE,
    body TEXT NOT NULL
);
";

pub fn open_in_memory() -> rusqlite::Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

pub fn sqlite_smoke() -> Result<(), String> {
    let mut conn = open_in_memory().map_err(|err| err.to_string())?;
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .map_err(|err| err.to_string())?;
    if fk != 1 {
        return Err(format!("foreign_keys pragma was {fk}"));
    }
    let tx = conn.transaction().map_err(|err| err.to_string())?;
    tx.execute("INSERT INTO player (id, name) VALUES (1, 'spike')", [])
        .map_err(|err| err.to_string())?;
    tx.execute("INSERT INTO note (player_id, body) VALUES (1, 'smoke')", [])
        .map_err(|err| err.to_string())?;
    tx.commit().map_err(|err| err.to_string())?;
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM note", [], |row| row.get(0))
        .map_err(|err| err.to_string())?;
    if count != 1 {
        return Err(format!("expected one note, got {count}"));
    }
    Ok(())
}

pub fn health() -> Health {
    match sqlite_smoke() {
        Ok(()) => Health {
            ok: true,
            app: "Player Notes".to_string(),
            component: "spike-core".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            sqlite: "bundled-rusqlite-in-memory-fk-smoke-passed".to_string(),
        },
        Err(err) => Health {
            ok: false,
            app: "Player Notes".to_string(),
            component: "spike-core".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            sqlite: format!("smoke-failed: {err}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_reports_sqlite_smoke_success() {
        let result = health();
        assert!(result.ok, "sqlite smoke failed: {}", result.sqlite);
        assert_eq!(result.app, "Player Notes");
        assert_eq!(result.component, "spike-core");
        assert!(result.sqlite.contains("passed"));
    }

    #[test]
    fn foreign_keys_are_enabled_and_enforced() {
        let conn = open_in_memory().expect("open in-memory db");
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .expect("read pragma");
        assert_eq!(fk, 1);
        assert!(conn
            .execute(
                "INSERT INTO note (player_id, body) VALUES (999, 'orphan')",
                []
            )
            .is_err());
        conn.execute("INSERT INTO player (id, name) VALUES (1, 'p')", [])
            .expect("insert parent");
        conn.execute("INSERT INTO note (player_id, body) VALUES (1, 'ok')", [])
            .expect("insert child with parent");
    }

    #[test]
    fn transaction_rollback_discards_rows() {
        let mut conn = open_in_memory().expect("open in-memory db");
        let tx = conn.transaction().expect("begin transaction");
        tx.execute("INSERT INTO player (id, name) VALUES (7, 'rollback')", [])
            .expect("insert in transaction");
        tx.rollback().expect("rollback");
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM player WHERE id = 7", [], |row| {
                row.get(0)
            })
            .expect("count rows");
        assert_eq!(count, 0);
    }

    #[test]
    fn transaction_commit_persists_rows() {
        let mut conn = open_in_memory().expect("open in-memory db");
        let tx = conn.transaction().expect("begin transaction");
        tx.execute("INSERT INTO player (id, name) VALUES (8, 'commit')", [])
            .expect("insert in transaction");
        tx.commit().expect("commit");
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM player WHERE id = 8", [], |row| {
                row.get(0)
            })
            .expect("count rows");
        assert_eq!(count, 1);
    }
}
