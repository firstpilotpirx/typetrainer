import type { LayoutRequest } from "../../../shared/api";
import type { LessonWish, StepsWish } from "./new-test";
import { STEPS_LENGTH, USUAL_LENGTH } from "./test-length";

/** What a session begins with. */
export interface TypingStart {
  readonly lesson?: LessonWish | undefined;
  readonly steps?: StepsWish | undefined;
  /** There is no test until the user starts one. */
  readonly resting: boolean;
  /** The chosen lengths of normal tests and of practice by steps, in seconds. */
  readonly lengths: { readonly test: number; readonly steps: number };
  /** The layout chosen last, until the trainer tells the kept one. */
  readonly layout?: LayoutRequest | undefined;
}

/** A normal test of the usual length. */
export const USUAL_START: TypingStart = { resting: false, lengths: { test: USUAL_LENGTH, steps: STEPS_LENGTH } };
