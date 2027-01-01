import type { PeriodRequest, SpotKindRequest, WeakSpotProgressResponse, WeakStateResponse } from "../../../shared/api";
import type { PickedSpot } from "./question";

/** Letters, combinations or words: how they are called and the name of their column. */
export interface WeakKind {
  readonly what: SpotKindRequest;
  readonly label: string;
  readonly one: string;
  readonly column: string;
}

export const WEAK_KINDS = [
  { what: "letters", label: "Letters", one: "letter", column: "Letter" },
  { what: "combinations", label: "Combinations", one: "combination", column: "Letters" },
  { what: "words", label: "Words", one: "word", column: "Word" },
] as const satisfies readonly WeakKind[];

/** How one of them went over a period. */
export interface WeakLine {
  readonly period: PeriodRequest;
  readonly spot: PickedSpot;
  readonly points: WeakSpotProgressResponse["points"];
}

const STATES: ReadonlyMap<WeakStateResponse, string> = new Map([
  ["new", "+ New"],
  ["worse", "↓ Worse"],
  ["same", "= Same"],
  ["better", "↑ Better"],
  ["learned", "✓ Learned"],
]);

/** Every state, the worst first. */
export const WEAK_STATES = [...STATES.keys()];

export function stateText(state: WeakStateResponse): string {
  return STATES.get(state) ?? state;
}

/** Which moment the first share of a period is of. */
export function thenText(period: PeriodRequest): string {
  return period === "all" ? "when it became weak" : `when the ${period} began`;
}
