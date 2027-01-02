import { isLetterName, type KeyPress } from "./key-name";

/** The keys held down, from the press to the release of each. */
export class HeldKeys {
  /** By the key of the keyboard: what it gave and whether that was right. */
  private readonly keys = new Map<string, readonly [name: string, isRight: boolean]>();

  /** Takes a key with its name in the journal; the letter it gave is right when it is the expected one. */
  press({ code, repeat }: KeyPress, name: string, expected: string | undefined): void {
    if (repeat) return;
    if (isLetterName(name)) this.keys.set(code, [name, name === expected]);
    // The name of Shift does not tell its side.
    else if (name === "Shift" || name === "Backspace") this.keys.set(code, [name === "Shift" ? code : name, true]);
  }

  release({ code }: KeyPress): void {
    this.keys.delete(code);
  }

  clear(): void {
    this.keys.clear();
  }

  /** What each held key gave, and whether it is right. */
  show(): ReadonlyMap<string, boolean> {
    return new Map(this.keys.values());
  }
}
