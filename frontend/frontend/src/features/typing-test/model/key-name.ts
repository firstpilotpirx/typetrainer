/** What the browser tells about a key. */
export type KeyPress = Readonly<
  Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "repeat" | "isComposing">
>;

const HOLDING_KEYS: ReadonlySet<string> = new Set(["Shift", "Control", "Alt", "Meta"]);
const NAMED_KEYS: ReadonlySet<string> = new Set(["Backspace", "Dead"]);

/** One letter, whatever the keyboard layout; a space is one too. */
export function isLetterName(name: string): boolean {
  return Array.from(name).length === 1;
}

/** Whether the key belongs to a shortcut of the browser or the system. */
export function isShortcut({ altKey, ctrlKey, metaKey }: KeyPress): boolean {
  return altKey || ctrlKey || metaKey;
}

/** The letter or the name the journal holds for a key. */
export function keyName(press: KeyPress): string {
  const { key, isComposing } = press;
  if (HOLDING_KEYS.has(key)) return key;
  if (isShortcut(press) || isComposing) return "Other";
  return isLetterName(key) || NAMED_KEYS.has(key) ? key : "Other";
}
