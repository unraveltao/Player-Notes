import test from "node:test";
import assert from "node:assert/strict";
import { playerMatches, updateDraft } from "../src/players.ts";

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
