import { expect, it } from "vitest";
import { textLines } from "./text-lines";
import { beginTyping, letterLook, removeLetter, typeLetter, type TypingState, wrongLetter } from "./typing-state";

const begin = (...words: readonly string[]) =>
  beginTyping(textLines(words.length > 0 ? words : ["their", "house"], false));
const type = (state: TypingState, letters: string) => Array.from(letters).reduce(typeLetter, state);
const looks = (state: TypingState, count: number) => Array.from({ length: count }, (_, at) => letterLook(state, at));

it("Right and wrong letters", () => {
  const state = type(begin(), "thri");

  expect(looks(state, 6)).toEqual(["right", "right", "wrong", "right", "current", "coming"]);
});

it("Corrected letter", () => {
  const state = typeLetter(removeLetter(type(begin(), "tx")), "h");

  expect(looks(state, 3)).toEqual(["right", "corrected", "current"]);
});

it("a place corrected by another wrong letter is wrong", () => {
  const state = typeLetter(removeLetter(type(begin(), "tx")), "y");

  expect(looks(state, 3)).toEqual(["right", "wrong", "current"]);
});

it("goes back into the earlier word and stops at the start", () => {
  const second = type(begin(), "their h");
  const back = removeLetter(removeLetter(second));

  expect(looks(back, 7)).toEqual(["right", "right", "right", "right", "right", "current", "coming"]);
  expect(removeLetter(begin())).toEqual(begin());
});

it("takes no letter after the last place", () => {
  const full = type(begin("a"), "a ");

  expect(typeLetter(full, "b")).toEqual(full);
});

/** The wrong letters in sight, by their places. */
const wrongLetters = (state: TypingState) =>
  Object.fromEntries(
    state.places.flatMap((_, at) => {
      const letter = wrongLetter(state, at);
      return letter === undefined ? [] : [[at, letter]];
    }),
  );

it("Wrong letter below the expected one", () => {
  expect(wrongLetters(type(begin(), "thri"))).toEqual({ 2: "r" });
});

it("Several wrong letters in a row", () => {
  expect(wrongLetters(type(begin(), "tjwi"))).toEqual({ 1: "j", 2: "w" });
});

it("Removed mistake", () => {
  const wrong = type(begin(), "thx");
  expect(wrongLetters(wrong)).toEqual({ 2: "x" });

  const removed = removeLetter(wrong);

  expect(wrongLetters(removed)).toEqual({});
  expect(wrongLetters(typeLetter(removed, "e"))).toEqual({});
});

it("Another wrong letter at the same place", () => {
  const state = typeLetter(removeLetter(type(begin(), "thx")), "w");

  expect(wrongLetters(state)).toEqual({ 2: "w" });
});

it("Wrong space", () => {
  expect(wrongLetters(type(begin(), "th "))).toEqual({ 2: "␣" });
});

it("Wrong Enter", () => {
  const state = type(beginTyping(textLines(["their", "house"], true)), "th↵");

  expect(wrongLetters(state)).toEqual({ 2: "↵" });
});
