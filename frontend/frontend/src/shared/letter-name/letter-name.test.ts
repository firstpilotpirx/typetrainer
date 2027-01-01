import { expect, it } from "vitest";
import { letterNames } from "./letter-name";

it.each([
  ["b", "b"],
  [" ", "space"],
  ["↵", "Enter"],
  ["e th", "e space th"],
  ["e↵", "e Enter"],
])("shows %j as %s", (letters, text) => {
  expect(letterNames(letters)).toBe(text);
});
