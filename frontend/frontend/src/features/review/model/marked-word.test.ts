import { expect, it } from "vitest";
import { markedWord } from "./marked-word";

it.each([
  ["in the middle", "through", 3, "o", ["thr", "o", "ugh"]],
  ["of several letters", "house", 1, "ous", ["h", "ous", "e"]],
  ["over the end of the word", "house", 4, "e ", ["hous", "e␣", ""]],
  ["at the space after the word", "the", 3, " ", ["the", "␣", ""]],
])("marks a mistake %s", (_, word, at, needed, parts) => {
  expect(markedWord({ word, at, needed })).toEqual(parts);
});
