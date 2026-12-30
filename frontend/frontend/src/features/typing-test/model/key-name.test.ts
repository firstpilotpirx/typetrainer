import { expect, it } from "vitest";
import { isLetterName, keyName } from "./key-name";

const plain = { code: "", altKey: false, ctrlKey: false, metaKey: false, repeat: false, isComposing: false };

it.each([
  ["a", {}, "a"],
  ["Ф", {}, "Ф"],
  [" ", {}, " "],
  ["😀", {}, "😀"],
  ["Backspace", {}, "Backspace"],
  ["Shift", {}, "Shift"],
  ["Alt", { altKey: true }, "Alt"],
  ["Meta", { metaKey: true }, "Meta"],
  ["Control", { ctrlKey: true }, "Control"],
  ["c", { metaKey: true }, "Other"],
  ["Backspace", { altKey: true }, "Other"],
  ["[", { altKey: true }, "["],
  ["ArrowLeft", { altKey: true }, "Other"],
  ["[", { altKey: true, ctrlKey: true }, "Other"],
  ["[", { altKey: true, metaKey: true }, "Other"],
  ["w", { ctrlKey: true }, "Other"],
  ["a", { isComposing: true }, "Other"],
  ["ArrowLeft", {}, "Other"],
  ["Enter", {}, "Other"],
  ["Unidentified", {}, "Other"],
])("%s with %o is %s", (key, held, name) => {
  expect(keyName({ ...plain, key, ...held }, "a")).toBe(name);
});

it.each(["^", "~", "'", '"', "`"])("Dead key: it is the expected %s", (expected) => {
  expect(keyName({ ...plain, key: "Dead" }, expected)).toBe(expected);
  expect(keyName({ ...plain, key: "Dead", altKey: true }, expected)).toBe(expected);
});

it("a dead key is no other letter", () => {
  expect(keyName({ ...plain, key: "Dead" }, "a")).toBe("Other");
  expect(keyName({ ...plain, key: "Dead", altKey: true }, "[")).toBe("Other");
  expect(keyName({ ...plain, key: "Dead", ctrlKey: true }, "~")).toBe("Other");
});

it.each([
  [{}, "↵"],
  [{ altKey: true }, "Other"],
  [{ ctrlKey: true }, "Other"],
  [{ metaKey: true }, "Other"],
  [{ isComposing: true }, "Other"],
])("Enter with %o is %s in a text with Enter", (held, name) => {
  expect(keyName({ ...plain, key: "Enter", ...held }, "a", true)).toBe(name);
});

it("tells letters from names", () => {
  expect(["a", " ", "😀", "Other", "Shift"].map(isLetterName)).toEqual([true, true, true, false, false]);
});
