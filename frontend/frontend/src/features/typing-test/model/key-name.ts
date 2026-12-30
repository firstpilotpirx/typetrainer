import { ENTER_SIGN } from "../../../shared/enter-sign";

/** What the browser tells about a key. */
export type KeyPress = Readonly<
  Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "repeat" | "isComposing">
>;

const HOLDING_KEYS: ReadonlySet<string> = new Set(["Shift", "Control", "Alt", "Meta"]);
/** The symbols a key gives only together with the next one. */
const DEAD_SYMBOLS: ReadonlySet<string> = new Set(["^", "~", "'", '"', "`"]);

/** One letter, whatever the keyboard layout; a space is one too. */
export function isLetterName(name: string): boolean {
  return Array.from(name).length === 1;
}

/** Whether the key belongs to a shortcut of the browser or the system. */
export function isShortcut({ altKey, ctrlKey, metaKey }: KeyPress): boolean {
  return altKey || ctrlKey || metaKey;
}

/**
 * The letter or the name the journal holds for a key. A symbol typed with Option is a letter too. The browser does not
 * tell the symbol of a dead key, so it is the expected one when a dead key can give that. Enter is a letter only in a
 * text that needs it.
 */
export function keyName(press: KeyPress, expected: string, enterAtLineEnd = false): string {
  const { key, altKey, ctrlKey, metaKey, isComposing } = press;
  if (HOLDING_KEYS.has(key)) return key;
  if (ctrlKey || metaKey || isComposing) return "Other";
  if (key === "Enter" && enterAtLineEnd && !altKey) return ENTER_SIGN;
  if (key === "Dead") return DEAD_SYMBOLS.has(expected) ? expected : "Other";
  return isLetterName(key) || (key === "Backspace" && !altKey) ? key : "Other";
}
