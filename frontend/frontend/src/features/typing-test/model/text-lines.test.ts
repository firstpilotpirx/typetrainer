import { expect, it } from "vitest";
import { textLines } from "./text-lines";

const words = "their house would never change after three other people learned".split(" ");

it("cuts the text at spaces into lines of at most 44 letters", () => {
  expect(textLines(words, false)).toEqual([
    { start: 0, letters: "their house would never change after three " },
    { start: 43, letters: "other people learned " },
  ]);
});

it("ends every line with Enter instead of the space when it is asked for", () => {
  expect(textLines(words, true)).toEqual([
    { start: 0, letters: "their house would never change after three↵" },
    { start: 43, letters: "other people learned↵" },
  ]);
});

it("gives a word longer than a line a line of its own", () => {
  const long = "a".repeat(50);

  expect(textLines([long, "b"], false)).toEqual([
    { start: 0, letters: `${long} ` },
    { start: 51, letters: "b " },
  ]);
});
