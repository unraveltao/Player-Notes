import test from "node:test";
import assert from "node:assert/strict";
import { readStroke, modifierKey, supportedPreference } from "../src/shortcut.ts";

const modifiers = { ctrlKey: true, altKey: true, shiftKey: false, metaKey: false };

test("records physical keys independent of IME text", () => {
  assert.equal(readStroke({ ...modifiers, code: "AltRight" }), null);
  assert.equal(readStroke({ ...modifiers, shiftKey: true, code: "KeyP" }), "Ctrl+Alt+Shift+P");
  assert.equal(readStroke({ ...modifiers, code: "Digit0" }), "Ctrl+Alt+0");
  assert.equal(readStroke({ ...modifiers, code: "F11" }), "Ctrl+Alt+F11");
});

test("rejects common editing shortcuts, Windows keys and unsupported codes", () => {
  for (const event of [

    { ...modifiers, altKey: false, code: "KeyC" },
    { ...modifiers, metaKey: true, code: "KeyP" },
    { ...modifiers, code: "F12" },
    { ...modifiers, code: "Delete" },
  ]) assert.throws(() => readStroke(event));
});

test("typing letters never binds a shortcut, including old preferences", () => {
  const plain = { ...modifiers, ctrlKey: false, altKey: false };
  for(const code of ["KeyA","KeyW","KeyP","KeyN"]) assert.throws(()=>readStroke({...plain,code}));
  for(const old of ["A+W","P>N"]) assert.equal(supportedPreference(old),"Ctrl+Alt+V");
  for(const key of ["Ctrl","Shift","Alt"]) assert.equal(supportedPreference(key+"+"+key),key+"+"+key);
  assert.equal(modifierKey("ControlLeft"),"Ctrl");
  assert.equal(modifierKey("AltRight"),"Alt");
  assert.equal(modifierKey("ShiftLeft"),"Shift");
  assert.equal(modifierKey("KeyP"),"");
});

test("accepts single modifiers, function keys and numpad", () => {
  const base = { ...modifiers, ctrlKey: false, altKey: false };
  assert.equal(readStroke({ ...base, code: "F8" }), "F8");
  assert.equal(readStroke({ ...base, shiftKey: true, code: "F13" }), "Shift+F13");
  assert.equal(readStroke({ ...base, altKey: true, code: "KeyV" }), "Alt+V");
  assert.equal(readStroke({ ...base, ctrlKey: true, code: "Numpad2" }), "Ctrl+Numpad2");
  assert.throws(() => readStroke({ ...base, shiftKey: true, code: "KeyN" }));
  assert.throws(() => readStroke({ ...base, code: "Digit5" }));
});
