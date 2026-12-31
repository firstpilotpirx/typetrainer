import type { LadderSpotRequest, WeakSpotReportResponse, WeakSpotResponse } from "../../../shared/api";
import { percentText } from "../../../shared/percent";

/** Which kind of the listed spots is practised first: a slip is mostly in the movement between letters. */
const PRACTISED_FIRST = ["combinations", "letters", "words", "symbols", "numbers"] as const;

/** The share of right ones, in thousandths of a percent, below which the bar is full. */
const FULL_BELOW = 70_000;
const ALL_RIGHT = 100_000;
const PERCENT = 100;

/** The listed spots of one kind; none while none is listed. */
export function worstSpots(report: WeakSpotReportResponse): readonly LadderSpotRequest[] {
  const lists = [report.combinations, report.letters, report.words, report.symbols];
  const listed = lists.flatMap(({ spots }) => spots);
  const kind = PRACTISED_FIRST.find((what) => listed.some((spot) => spot.what === what));
  return listed.filter(({ what }) => what === kind).map(({ what, name }) => ({ what, name }));
}

/** The share of right ones and the time, when there is one. */
export function spotText({ right, delay_ms: delay }: WeakSpotResponse): string {
  return delay === undefined ? percentText(right) : `${percentText(right)} · ${String(delay)} ms`;
}

/** How much of the bar is filled: the more mistakes, the more. */
export function barWidth(right: number): string {
  const filled = ((ALL_RIGHT - right) / (ALL_RIGHT - FULL_BELOW)) * PERCENT;
  return `${String(Math.min(filled, PERCENT))}%`;
}
