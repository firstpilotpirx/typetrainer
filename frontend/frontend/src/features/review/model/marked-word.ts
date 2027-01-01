import type { ReviewedMistakeResponse } from "../../../shared/api";

/** A space that can be seen. */
const SPACE_SIGN = "␣";

/** The word of a mistake in three parts: before the mistyped letters, these letters, and after them. */
export function markedWord({
  word,
  at,
  needed,
}: Pick<ReviewedMistakeResponse, "word" | "at" | "needed">): readonly [string, string, string] {
  return [word.slice(0, at), needed.replaceAll(" ", SPACE_SIGN), word.slice(at + needed.length)];
}
