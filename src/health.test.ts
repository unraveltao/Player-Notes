import test from "node:test";
import assert from "node:assert/strict";
import { isHealth, isTauriRuntime } from "./health.ts";

test("detects the Tauri runtime marker", () => {
  assert.equal(isTauriRuntime({ __TAURI_INTERNALS__: {} }), true);
});

test("rejects non-Tauri scopes", () => {
  assert.equal(isTauriRuntime(undefined), false);
  assert.equal(isTauriRuntime(null), false);
  assert.equal(isTauriRuntime({}), false);
  assert.equal(isTauriRuntime("browser"), false);
});

test("accepts a valid health payload", () => {
  assert.equal(
    isHealth({
      ok: true,
      app: "Player Notes",
      component: "spike-core",
      version: "0.1.0",
      sqlite: "bundled-rusqlite-in-memory-fk-smoke-passed"
    }),
    true
  );
});

test("rejects malformed health payloads", () => {
  assert.equal(isHealth(null), false);
  assert.equal(isHealth({ ok: true }), false);
  assert.equal(isHealth({ ok: "yes", app: "x", component: "x", version: "1", sqlite: "x" }), false);
});
