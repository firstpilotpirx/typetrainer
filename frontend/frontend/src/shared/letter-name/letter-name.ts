import { ENTER_SIGN } from "../enter-sign";

/** Letters to read, with a name for each that is hard to see. */
export function letterNames(letters: string): string {
  return letters.replaceAll(" ", " space ").replaceAll(ENTER_SIGN, " Enter ").trim();
}
