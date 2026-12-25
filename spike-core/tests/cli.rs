use serde_json::Value;
use spike_core::store::{now, Store};
use std::{fs, path::PathBuf, process::Command};

struct Home(PathBuf);
impl Home {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pn-{label}-{}-{}", std::process::id(), now()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn run(&self, args: &[&str], ok: bool) -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_pn"))
            .env("PLAYER_NOTES_HOME", &self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            ok,
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(if ok { &out.stdout } else { &out.stderr }).unwrap()
    }
    fn pn(&self, args: &[&str]) -> Value {
        self.run(args, true)
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn crud_reopen_and_conflict() {
    let h = Home::new("crud");
    h.run(&["players", "list"], false);
    assert!(!h.0.join("player-notes.db").exists());
    let p = h.pn(&["players", "add", "夜航", "长期"]);
    let id = format!("id:{}", p["player"]["id"].as_str().unwrap());
    h.pn(&["players", "pin", &id]);
    let mut desktop = Store::open(&h.0, true).unwrap();
    let mut stale = desktop.read().unwrap();
    stale.players[0].text = "draft".into();
    h.pn(&["players", "rename", &id, "Moon"]);
    assert!(desktop.save(&stale).unwrap_err().contains("CONFLICT"));
    assert_eq!(h.pn(&["players", "list"])["pins"][0], "Moon");
    h.pn(&["players", "summary", "moon", "patient"]);
    let o = h.pn(&["observations", "add", "Moon", "first"]);
    let oid = o["observation"]["id"].as_str().unwrap();
    h.pn(&["observations", "update", &id, oid, "second"]);
    assert_eq!(
        h.pn(&["observations", "get", &id, oid])["observation"]["text"],
        "second"
    );
    assert_eq!(
        h.pn(&["players", "search", "second"])["players"][0]["summary"],
        "patient"
    );
    let before = h.pn(&["export"]);
    h.run(&["players", "add", "MOON"], false);
    h.run(&["observations", "add", "Moon", " "], false);
    h.run(&["--if-revision", "1", "players", "delete", "Moon"], false);
    assert_eq!(h.pn(&["export"]), before);
    h.pn(&["observations", "delete", "Moon", oid]);
    h.pn(&["players", "delete", "Moon"]);
    assert_eq!(h.pn(&["stats"])["pins"], 0);
    assert!(desktop.read().unwrap().players.is_empty());
}

#[test]
fn migration_preserves_drafts_and_roundtrips() {
    let h = Home::new("import");
    let file = h.0.join("legacy.json");
    fs::write(&file,r#"[{"name":"A","text":"笔记","updatedAt":42},{"name":"B","text":"draft","confirmed":"old"}]"#).unwrap();
    h.pn(&["import", file.to_str().unwrap()]);
    h.run(&["import", file.to_str().unwrap()], false);
    let b = h.pn(&["export"]);
    assert_eq!(b["players"][0]["summary"], "笔记");
    assert_eq!(b["players"][0]["updatedAt"], 42);
    assert_eq!(b["players"][1]["summaryDraft"], "draft");
    assert_eq!(b["players"][1]["summary"], "old");
    let backup = h.pn(&["backup"]);
    let restored = Home::new("restore");
    restored.pn(&["import", backup["path"].as_str().unwrap()]);
    assert_eq!(restored.pn(&["export"]), b);
    restored.pn(&["doctor"]);
    restored.pn(&["players", "delete", "A"]);
    let daily = fs::read(restored.0.join("backups/daily-0.json")).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&daily).unwrap(), b);
}
