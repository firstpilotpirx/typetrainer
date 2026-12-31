import type { LadderStepResponse } from "../api";

/** The steps of practice of mistakes in their order, with the name of each. */
export const STEP_NAMES: ReadonlyMap<LadderStepResponse, string> = new Map([
  ["keys", "Keys"],
  ["combinations", "Combinations"],
  ["words", "Words"],
  ["mixed", "Mixed"],
]);
