import { expect, it } from "vitest";
import { textPlaces } from "./text-places";

it("gives every letter its word and position, the space after a word the last one", () => {
  expect(textPlaces(["at", "a"])).toEqual([
    { letter: "a", word: 0, position: 0 },
    { letter: "t", word: 0, position: 1 },
    { letter: " ", word: 0, position: 2 },
    { letter: "a", word: 1, position: 0 },
    { letter: " ", word: 1, position: 1 },
  ]);
});
