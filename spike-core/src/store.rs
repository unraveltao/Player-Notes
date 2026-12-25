//! Shared persistence boundary for the desktop and pn. Only the selected
//! player's document changes on a note edit; one revision covers a full commit.
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Observation {
    pub id: String,
    pub text: String,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// Uncommitted observation, kept separately from recorded observations.
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_draft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editing_id: Option<String>,
    pub observations: Vec<Observation>,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Notebook {
    pub version: u32,
    pub revision: u64,
    pub players: Vec<Player>,
    pub pins: Vec<String>,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn directory() -> Result<PathBuf> {
    if let Some(dir) = env::var_os("PLAYER_NOTES_HOME") {
        let path = PathBuf::from(dir);
        return if path.is_absolute() {
            Ok(path)
        } else {
            Err("PLAYER_NOTES_HOME must be absolute".into())
        };
    }
    env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("PlayerNotes"))
        .ok_or_else(|| "Set PLAYER_NOTES_HOME to an absolute directory".into())
}

fn db_error(e: rusqlite::Error) -> String {
    format!("SQLite: {e}")
}

fn json<T: Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|e| e.to_string())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Notebook {
    pub fn validate(&self) -> Result<()> {
        if self.version != 1 {
            return Err("Unsupported export format".into());
        }
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        let mut exact = HashSet::new();
        for p in &self.players {
            if !valid_id(&p.id)
                || !ids.insert(&p.id)
                || p.name.trim().is_empty()
                || p.name != p.name.trim()
                || p.name.encode_utf16().count() > 80
                || p.name.contains([',', '，', '、', '\n', '\r', '\0'])
                || !names.insert(p.name.to_lowercase())
            {
                return Err("Invalid or duplicate player name or ID".into());
            }
            exact.insert(&p.name);
            let mut entries = HashSet::new();
            for obs in &p.observations {
                if !valid_id(&obs.id) || !entries.insert(&obs.id) || obs.text.trim().is_empty() {
                    return Err("Invalid observation or duplicate observation ID".into());
                }
            }
            if p.editing_id
                .as_ref()
                .is_some_and(|id| !entries.contains(id))
            {
                return Err("Draft references a missing observation".into());
            }
        }
        for pin in &self.pins {
            if !exact.remove(pin) {
                return Err("Unknown or duplicate pin".into());
            }
        }
        Ok(())
    }
}

pub struct Store {
    conn: Connection,
    dir: PathBuf,
}

impl Store {
    pub fn open(dir: &Path, writable: bool) -> Result<Self> {
        let path = dir.join("player-notes.db");
        let mut flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
        if writable {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
        }
        let mut conn = Connection::open_with_flags(path, flags).map_err(db_error)?;
        conn.busy_timeout(Duration::from_secs(4))
            .map_err(db_error)?;
        if writable {
            let tx = conn
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(db_error)?;
            let version: i64 = tx
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .map_err(db_error)?;
            if version == 0 {
                let count: i64 = tx
                    .query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))
                    .map_err(db_error)?;
                if count != 0 {
                    return Err("Unrecognized database. No changes made.".into());
                }
                tx.execute_batch("CREATE TABLE library (id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL,pins TEXT NOT NULL,backup_day INTEGER);
                    INSERT INTO library VALUES(1,0,'[]',NULL);
                    CREATE TABLE players (id TEXT PRIMARY KEY NOT NULL, position INTEGER NOT NULL, body TEXT NOT NULL);
                    PRAGMA user_version=1;").map_err(db_error)?;
            }
            tx.commit().map_err(db_error)?;
        }
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(db_error)?;
        if version != 1 {
            return Err("Unsupported database version".into());
        }
        Ok(Self {
            conn,
            dir: dir.into(),
        })
    }

    pub fn id(&self) -> Result<String> {
        self.conn
            .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
            .map_err(db_error)
    }

    pub fn revision(&self) -> Result<u64> {
        self.conn
            .query_row("SELECT revision FROM library WHERE id=1", [], |r| r.get(0))
            .map_err(db_error)
    }

    pub fn read(&self) -> Result<Notebook> {
        let tx = self.conn.unchecked_transaction().map_err(db_error)?;
        let (revision, pins): (u64, String) = tx
            .query_row("SELECT revision,pins FROM library WHERE id=1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .map_err(db_error)?;
        let mut players = Vec::new();
        {
            let mut stmt = tx
                .prepare("SELECT id,body FROM players ORDER BY position")
                .map_err(db_error)?;
            let mut rows = stmt.query([]).map_err(db_error)?;
            while let Some(row) = rows.next().map_err(db_error)? {
                let body: String = row.get(1).map_err(db_error)?;
                let player: Player = serde_json::from_str(&body)
                    .map_err(|_| "Invalid player data. Restore a backup.")?;
                if row.get::<_, String>(0).map_err(db_error)? != player.id {
                    return Err("Invalid player ID".into());
                }
                players.push(player);
            }
        }
        let book = Notebook {
            version: 1,
            revision,
            pins: serde_json::from_str(&pins).map_err(|_| "Invalid pin data")?,
            players,
        };
        book.validate()?;
        tx.commit().map_err(db_error)?;
        Ok(book)
    }

    pub fn save(&mut self, book: &Notebook) -> Result<u64> {
        book.validate()?;
        let before = self.read()?;
        if before.revision != book.revision {
            return Err("CONFLICT: data changed; reload and retry".into());
        }
        if before == *book {
            return Ok(before.revision);
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db_error)?;
        let day = now() / 86_400_000;
        let (rev, backup): (u64, Option<u64>) = tx
            .query_row(
                "SELECT revision,backup_day FROM library WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(db_error)?;
        if rev != book.revision {
            return Err("CONFLICT: data changed; reload and retry".into());
        }
        if backup != Some(day) && !before.players.is_empty() {
            snapshot(&self.dir, &before, true)?;
        }
        let mut previous: HashMap<_, _> = before
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| (&p.id, (i, p)))
            .collect();
        for (index, player) in book.players.iter().enumerate() {
            match previous.remove(&player.id) {
                Some((old, p)) if p == player => {
                    if index != old {
                        tx.execute(
                            "UPDATE players SET position=? WHERE id=?",
                            params![index, player.id],
                        )
                        .map_err(db_error)?;
                    }
                }
                _ => {
                    tx.execute("INSERT INTO players(id,position,body) VALUES(?,?,?)
                        ON CONFLICT(id) DO UPDATE SET position=excluded.position,body=excluded.body",
                        params![player.id,index,json(player)?]).map_err(db_error)?;
                }
            }
        }
        for id in previous.keys() {
            tx.execute("DELETE FROM players WHERE id=?", [id])
                .map_err(db_error)?;
        }
        tx.execute(
            "UPDATE library SET revision=revision+1,pins=?,backup_day=? WHERE id=1",
            params![
                json(&book.pins)?,
                if before.players.is_empty() {
                    backup
                } else {
                    Some(day)
                }
            ],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        Ok(rev + 1)
    }

    pub fn backup(&self) -> Result<PathBuf> {
        snapshot(&self.dir, &self.read()?, false)
    }

    pub fn check(&self) -> Result<()> {
        let result: String = self
            .conn
            .query_row("PRAGMA quick_check", [], |r| r.get(0))
            .map_err(db_error)?;
        if result != "ok" {
            return Err("SQLite integrity check failed".into());
        }
        self.read().map(|_| ())
    }
}

// Daily snapshots rotate through seven app-owned slots. A restore imports
// into an empty library; manual snapshots are never rotated.
fn snapshot(dir: &Path, book: &Notebook, daily: bool) -> Result<PathBuf> {
    use std::io::Write;
    let root = dir.join("backups");
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let path = if daily {
        (0..7)
            .map(|i| root.join(format!("daily-{i}.json")))
            .min_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
            .unwrap()
    } else {
        root.join(format!(
            "manual-{}-{}-{}.json",
            now(),
            book.revision,
            std::process::id()
        ))
    };
    let temp = path.with_extension(format!("{}.{}.tmp", std::process::id(), now()));
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    out.write_all(json(book)?.as_bytes())
        .and_then(|_| out.sync_all())
        .map_err(|e| e.to_string())?;
    drop(out);
    fs::rename(temp, &path).map_err(|e| e.to_string())?;
    Ok(path)
}
