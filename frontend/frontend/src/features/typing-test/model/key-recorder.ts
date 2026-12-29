import type { KeyEventRequest } from "../../../shared/api";
import type { LetterPlace } from "./text-places";

interface KeyRelease {
  /** Which key of the keyboard it is. */
  readonly code: string;
  readonly typed: string;
  readonly place: LetterPlace;
  readonly atMs: number;
}

interface RecordedPress extends KeyRelease {
  readonly correction: boolean;
}

/** Turns the keys of one test into numbered events. */
export class KeyRecorder {
  private seq = 0;
  private readonly held = new Map<string, Pick<KeyRelease, "typed" | "place">>();

  press({ code, typed, place, atMs, correction }: RecordedPress): KeyEventRequest {
    this.held.set(code, { typed, place });
    return this.event("press", { typed, place }, atMs, correction);
  }

  /** The release of a key stands at the place of its press, when that was in the test. */
  release({ code, typed, place, atMs }: KeyRelease): KeyEventRequest {
    const pressed = this.held.get(code) ?? { typed, place };
    this.held.delete(code);
    return this.event("release", pressed, atMs, false);
  }

  private event(
    kind: KeyEventRequest["kind"],
    { typed, place }: Pick<KeyRelease, "typed" | "place">,
    atMs: number,
    correction: boolean,
  ): KeyEventRequest {
    const seq = this.seq;
    this.seq += 1;
    const { letter: expected, word, position } = place;
    return { seq, kind, at_ms: atMs, expected, typed, word, position, correction };
  }
}
