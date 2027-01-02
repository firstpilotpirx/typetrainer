import type { PracticeKindRequest } from "../api";

/** Every kind of what can be trained, with its name. */
export const KINDS: readonly (readonly [PracticeKindRequest, string])[] = [
  ["letters", "Letters"],
  ["combinations", "Combinations"],
  ["words", "Words"],
  ["numbers", "Numbers"],
  ["symbols", "Symbols"],
];
