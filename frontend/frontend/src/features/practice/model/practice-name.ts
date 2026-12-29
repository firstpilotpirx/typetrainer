import type { PracticeKindRequest, PracticeRequest } from "../../../shared/api";

/** Every kind of practice with the name of its button. */
export const KINDS: readonly (readonly [PracticeKindRequest, string])[] = [
  ["letters", "Letters"],
  ["combinations", "Combinations"],
  ["words", "Words"],
  ["numbers", "Numbers"],
  ["symbols", "Symbols"],
];

const wordsOf = (group: string) => group.replaceAll("-", " ");

/** What the button of a group shows. */
export function groupLabel(what: PracticeKindRequest, group: string): string {
  const words = wordsOf(group);
  return what === "combinations" ? `${words} letters` : words.charAt(0).toUpperCase() + words.slice(1);
}

/** What is trained, in a few words. */
export function practiceName({ what, group, chosen }: PracticeRequest): string {
  if (chosen.length > 0) return chosen.join(" ");
  if (what === "combinations") return `combinations of ${group} letters`;
  if (what === "words" || group === "all") return `${group} ${what}`;
  return what === "numbers" ? `numbers of the ${wordsOf(group)}` : wordsOf(group);
}
