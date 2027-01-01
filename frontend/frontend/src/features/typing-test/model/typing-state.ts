import type { LetterLookEnum } from "./letter-look-enum";
import type { TextLine } from "./text-lines";
import { type LetterPlace, textPlaces } from "./text-places";

/** Stands for a wrongly typed space, which has no letter to show. */
const SPACE_SIGN = "␣";

/** How far a text is typed. */
export interface TypingState {
  readonly places: readonly LetterPlace[];
  /** What stands in the places before the cursor. */
  readonly typed: readonly string[];
  /** The places that held a wrong letter at any time. */
  readonly mistakes: ReadonlySet<number>;
}

export function beginTyping(lines: readonly TextLine[]): TypingState {
  return { places: textPlaces(lines), typed: [], mistakes: new Set() };
}

/** The text got more lines; what is typed stays. */
export function growText(state: TypingState, lines: readonly TextLine[]): TypingState {
  return { ...state, places: textPlaces(lines) };
}

/** Puts a letter, right or wrong, into the place of the cursor and moves the cursor on. */
export function typeLetter(state: TypingState, letter: string): TypingState {
  const { places, typed, mistakes } = state;
  const place = places.at(typed.length);
  if (place === undefined) return state;
  return {
    places,
    typed: [...typed, letter],
    mistakes: letter === place.letter ? mistakes : new Set([...mistakes, typed.length]),
  };
}

/** Empties the place before the cursor and moves the cursor there. */
export function removeLetter(state: TypingState): TypingState {
  return { ...state, typed: state.typed.slice(0, -1) };
}

export function letterLook({ places, typed, mistakes }: TypingState, place: number): LetterLookEnum {
  if (place > typed.length) return "coming";
  if (place === typed.length) return "current";
  if (typed.at(place) !== places.at(place)?.letter) return "wrong";
  return mistakes.has(place) ? "corrected" : "right";
}

/** The wrong letter that stands in a place, a space as its sign; nothing in any other place. */
export function wrongLetter(state: TypingState, place: number): string | undefined {
  if (letterLook(state, place) !== "wrong") return undefined;
  const letter = state.typed.at(place);
  return letter === " " ? SPACE_SIGN : letter;
}
