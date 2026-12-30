import { expect, it } from "vitest";
import { textLines } from "./text-lines";
import { textPlaces } from "./text-places";

it("gives every letter its word and position, the space after a word the last one", () => {
  expect(textPlaces(textLines(["at", "a"], false))).toEqual([
    { letter: "a", word: 0, position: 0 },
    { letter: "t", word: 0, position: 1 },
    { letter: " ", word: 0, position: 2 },
    { letter: "a", word: 1, position: 0 },
    { letter: " ", word: 1, position: 1 },
  ]);
});

it("Enter stands at the place of the space it replaces, and the words go on in the next line", () => {
  const long = "a".repeat(44);

  const places = textPlaces(textLines([long, "b"], true));

  expect(places.slice(-3)).toEqual([
    { letter: "↵", word: 0, position: 44 },
    { letter: "b", word: 1, position: 0 },
    { letter: "↵", word: 1, position: 1 },
  ]);
});
