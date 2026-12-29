import { expect, it } from "vitest";
import { isLetterName, keyName } from "./key-name";

const plain = { code: "", altKey: false, ctrlKey: false, metaKey: false, repeat: false, isComposing: false };

it.each([
  ["a", {}, "a"],
  ["Ф", {}, "Ф"],
  [" ", {}, " "],
  ["😀", {}, "😀"],
  ["Backspace", {}, "Backspace"],
  ["Dead", {}, "Dead"],
  ["Shift", {}, "Shift"],
  ["Alt", { altKey: true }, "Alt"],
  ["Meta", { metaKey: true }, "Meta"],
  ["Control", { ctrlKey: true }, "Control"],
  ["c", { metaKey: true }, "Other"],
  ["Backspace", { altKey: true }, "Other"],
  ["Dead", { altKey: true }, "Other"],
  ["w", { ctrlKey: true }, "Other"],
  ["a", { isComposing: true }, "Other"],
  ["ArrowLeft", {}, "Other"],
  ["Enter", {}, "Other"],
  ["Unidentified", {}, "Other"],
])("%s with %o is %s", (key, held, name) => {
  expect(keyName({ ...plain, key, ...held })).toBe(name);
});

it("tells letters from names", () => {
  expect(["a", " ", "😀", "Other", "Shift"].map(isLetterName)).toEqual([true, true, true, false, false]);
});
