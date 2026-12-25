import test from "node:test";
import assert from "node:assert/strict";
import { changePlayer, playerMatches, updateDraft } from "../src/players.ts";

const players = ["BlueRiver", "RiverStone", "RiverFox", "R", "夜航"].map(name => ({ name, text: "" }));

test("one character ranks exact then prefix then substring, preserving recency", () => {
  assert.deepEqual(playerMatches(players, " r ").map(p => p.name), ["R", "RiverStone", "RiverFox", "BlueRiver"]);
  assert.deepEqual(playerMatches(players, "夜"), [players[4]]);
  assert.equal(playerMatches(players, "nobody").length, 0);
  assert.deepEqual(playerMatches(players, ""), players);
});

test("editing moves one player to the front without losing other drafts", () => {
  const first = updateDraft(players, { name: "RiverFox", text: "草稿" });
  const second = updateDraft(first, { name: "夜航", text: "另一条" });
  assert.equal(second.length, players.length);
  assert.equal(playerMatches(second, "Riv")[0].text, "草稿");
  assert.equal(second[0].text, "另一条");
  assert.equal(players[2].text, "");
});

test("multi-name queries deduplicate overlapping matches and preserve rank", () => {
  assert.deepEqual(playerMatches(players, "夜，river,FOX").map(p => p.name), ["RiverStone","RiverFox","夜航","BlueRiver"]);
  assert.deepEqual(playerMatches(players, "夜航、R").map(p=>p.name), ["R","夜航","RiverStone","RiverFox","BlueRiver"]);
});

test("rename preserves both note versions and pin order, rejects collisions", () => {
  const fox = { name: "Fox", text: "new", confirmed: "old", updatedAt: 42 };
  const before = [fox, players[0]];
  const pins = ["BlueRiver", "Fox"];
  const result = changePlayer(before, pins, "Fox", "Rename", " FOX ");
  assert.deepEqual(result.players, [{ ...fox, name: "FOX" }, players[0]]);
  assert.deepEqual(result.pins, ["BlueRiver", "FOX"]);
  for (const invalid of [" ", "a,b", "blueriver", "x".repeat(81)]) {
    assert.throws(() => changePlayer(before, pins, "Fox", "Rename", invalid));
  }
  assert.equal(before[0].name, "Fox");
});

test("clear forgets all note fields, delete removes only the chosen player and pin", () => {
  const fox = { name: "Fox", text: "new", confirmed: "old", updatedAt: 42 };
  const pins = ["Fox", "RiverFox"];
  const cleared = changePlayer([fox, players[2]], pins, "Fox", "Clear Note");
  assert.deepEqual(cleared, { players: [{ name: "Fox", text: "" }, players[2]], pins });
  const result = changePlayer(cleared.players, pins, "Fox", "Delete Player");
  assert.deepEqual(result, { players: [players[2]], pins: ["RiverFox"] });
  assert.deepEqual(playerMatches(result.players, "Fox"), [players[2]]);
});
