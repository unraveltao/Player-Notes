use serde::Deserialize;
use serde_json::{json, Value};
use spike_core::store::{directory, now, Notebook, Observation, Player, Result, Store};
use std::{
    env, fs,
    io::{self, Read, Write},
};

const HELP:&str = "pn [--if-revision N] [--stdin] COMMAND (UTF-8 JSON; --stdin supplies the last argument)
players list | search TERM | get PLAYER | add NAME [SUMMARY]
players rename PLAYER NAME | summary PLAYER TEXT | delete PLAYER | pin PLAYER | unpin PLAYER
observations list PLAYER | get PLAYER ID | add PLAYER TEXT | update PLAYER ID TEXT | delete PLAYER ID
export | import FILE [LEGACY_PINS_FILE] | backup | doctor | stats
PLAYER is a name or id:ID. Use name:NAME for literal prefixes. Writes are immediate.";

fn new_player(db: &Store, name: &str, summary: &str) -> Result<Player> {
    let t = now();
    Ok(Player {
        id: db.id()?,
        name: name.trim().into(),
        summary: summary.into(),
        text: String::new(),
        observations: vec![],
        summary_draft: None,
        editing_id: None,
        created_at: t,
        updated_at: t,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Legacy {
    name: String,
    text: String,
    confirmed: Option<String>,
    updated_at: Option<u64>,
}

fn import(db: &Store, path: &str, pins: Option<&str>) -> Result<Notebook> {
    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let data = data.trim_start_matches('\u{feff}');
    if !data.trim_start().starts_with('[') {
        if pins.is_some() {
            return Err("Pin file is for legacy arrays only".into());
        }
        return serde_json::from_str(data).map_err(|_| "Invalid notebook".into());
    }
    let rows: Vec<Legacy> = serde_json::from_str(data).map_err(|_| "Invalid legacy data")?;
    let mut players = Vec::new();
    for row in rows {
        let mut p = new_player(db, &row.name, row.confirmed.as_ref().unwrap_or(&row.text))?;
        if p.name != row.name {
            return Err("Legacy name has outer whitespace".into());
        }
        if row.text != p.summary {
            p.summary_draft = Some(row.text)
        }
        if let Some(t) = row.updated_at {
            p.created_at = t;
            p.updated_at = t
        }
        players.push(p);
    }
    let pins = match pins {
        Some(path) => serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|_| "Invalid pins")?,
        None => vec![],
    };
    Ok(Notebook {
        version: 1,
        revision: 0,
        players,
        pins,
    })
}

fn index(book: &Notebook, key: &str) -> Result<usize> {
    book.players
        .iter()
        .position(|p| match key.strip_prefix("id:") {
            Some(id) => p.id == id,
            None => {
                p.name.to_lowercase() == key.strip_prefix("name:").unwrap_or(key).to_lowercase()
            }
        })
        .ok_or_else(|| "Player not found".into())
}

fn run() -> Result<Value> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let mut expected = None;
    while let Some(arg) = args.first() {
        match arg.as_str() {
            "--if-revision" => {
                expected = Some(
                    args.get(1)
                        .ok_or("Missing revision")?
                        .parse::<u64>()
                        .map_err(|_| "Invalid revision")?,
                );
                args.drain(..2);
            }
            "--stdin" => {
                args.remove(0);
                let mut text = String::new();
                io::stdin()
                    .read_to_string(&mut text)
                    .map_err(|e| e.to_string())?;
                args.push(text);
                break;
            }
            "--json" => {
                args.remove(0);
            }
            _ => break,
        }
    }
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    let cmd = args.as_slice();
    if matches!(cmd, [] | ["--help"] | ["help"]) {
        return Ok(json!({"usage":HELP}));
    }
    let write = match cmd {
        ["players", "add", _]
        | ["players", "add" | "rename" | "summary", _, _]
        | ["players", "delete" | "pin" | "unpin", _]
        | ["observations", "update", _, _, _]
        | ["observations", "add" | "delete", _, _]
        | ["import", _]
        | ["import", _, _] => true,
        ["players", "list"]
        | ["players", "search" | "get", _]
        | ["observations", "list", _]
        | ["observations", "get", _, _]
        | ["export" | "backup" | "stats" | "doctor"] => false,
        _ => return Err(HELP.into()),
    };
    let mut db = Store::open(&directory()?, write)?;
    let mut book = db.read()?;
    if expected.is_some_and(|v| v != book.revision) {
        return Err("CONFLICT: revision changed".into());
    }
    let result = match cmd {
        ["export"] => return Ok(json!(book)),
        ["backup"] => return Ok(json!({"path":db.backup()?})),
        ["doctor"] => {
            db.check()?;
            json!({"ok":true})
        }
        ["stats"] => {
            json!({"players":book.players.len(),"observations":book.players.iter().map(|p|p.observations.len()).sum::<usize>(),"pins":book.pins.len()})
        }
        ["import", path, rest @ ..] => {
            if !book.players.is_empty() {
                return Err("Import requires an empty library".into());
            }
            let mut source = import(&db, path, rest.first().copied())?;
            source.revision = book.revision;
            book = source;
            json!({"imported":book.players.len()})
        }
        ["players", "list"] => json!({"players":book.players,"pins":book.pins}),
        ["players", "search", term] => {
            let q = term.to_lowercase();
            json!({"players":book.players.iter().filter(|p|p.name.to_lowercase().contains(&q)||p.summary.to_lowercase().contains(&q)||p.observations.iter().any(|o|o.text.to_lowercase().contains(&q))).collect::<Vec<_>>()})
        }
        ["players", "add", name, rest @ ..] => {
            let p = new_player(&db, name, rest.first().copied().unwrap_or(""))?;
            book.players.insert(0, p);
            json!({"player":book.players[0]})
        }
        [group, action, key, rest @ ..] => {
            let i = index(&book, key)?;
            let p = &mut book.players[i];
            let t = now();
            match (*group, *action, rest) {
                ("players", "delete", []) => {
                    book.pins.retain(|n| n != &p.name);
                    json!({"deleted":book.players.remove(i).id})
                }
                ("players", op, _) => {
                    match op {
                        "get" => {}
                        "pin" | "unpin" => {
                            book.pins.retain(|n| n != &p.name);
                            if op == "pin" {
                                book.pins.insert(0, p.name.clone())
                            }
                        }
                        "rename" => {
                            let name = rest[0].trim();
                            for n in &mut book.pins {
                                if *n == p.name {
                                    *n = name.into()
                                }
                            }
                            p.name = name.into();
                            p.updated_at = t
                        }
                        "summary" => {
                            p.summary = rest[0].into();
                            p.updated_at = t
                        }
                        _ => return Err(HELP.into()),
                    }
                    json!({"player":p,"pinned":book.pins.contains(&p.name)})
                }
                ("observations", "list", []) => json!({"observations":p.observations}),
                ("observations", "add", [text]) => {
                    p.observations.insert(
                        0,
                        Observation {
                            id: db.id()?,
                            text: text.to_string(),
                            created_at: t,
                            updated_at: t,
                        },
                    );
                    p.updated_at = t;
                    json!({"observation":p.observations[0]})
                }
                ("observations", op, [id, ..]) => {
                    let j = p
                        .observations
                        .iter()
                        .position(|o| o.id == *id)
                        .ok_or("Observation not found")?;
                    if op == "delete" {
                        if p.editing_id.as_deref() == Some(*id) {
                            p.editing_id = None;
                        }
                        p.updated_at = t;
                        json!({"deleted":p.observations.remove(j).id})
                    } else {
                        if op == "update" {
                            p.observations[j].text = rest[1].into();
                            p.observations[j].updated_at = t;
                            p.updated_at = t
                        }
                        json!({"observation":p.observations[j]})
                    }
                }
                _ => return Err(HELP.into()),
            }
        }
        _ => return Err(HELP.into()),
    };
    let mut result = result;
    result["revision"] = json!(if write {
        db.save(&book)?
    } else {
        book.revision
    });
    Ok(result)
}
fn main() {
    if let Err(error) =
        run().and_then(|value| writeln!(io::stdout().lock(), "{value}").map_err(|e| e.to_string()))
    {
        eprintln!("{}", json!({"error":error}));
        std::process::exit(1)
    }
}
