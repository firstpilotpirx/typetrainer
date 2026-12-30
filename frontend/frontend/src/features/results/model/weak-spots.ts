import type { PracticeRequest, WeakSpotReportResponse, WeakSpotResponse } from "../../../shared/api";
import { percentText } from "../../../shared/percent";

/** Which kind of the listed spots is practised first: a slip is mostly in the movement between letters. */
const PRACTISED_FIRST = ["combinations", "letters", "words", "symbols", "numbers"] as const;

/** The share of right ones, in thousandths of a percent, below which the bar is full. */
const FULL_BELOW = 70_000;
const ALL_RIGHT = 100_000;
const PERCENT = 100;

/** Practice of these spots, which are of one kind; nothing without a spot. */
export function practiceOf(
  spots: readonly Pick<WeakSpotResponse, "what" | "group" | "name">[],
): PracticeRequest | undefined {
  const [first] = spots;
  if (first === undefined) return undefined;
  const { what, group } = first;
  return { what, group, chosen: spots.map(({ name }) => name), capitals: false, by: "mistakes" };
}

/** Practice of the listed spots of one kind; nothing while none is listed. */
export function worstPractice(report: WeakSpotReportResponse): PracticeRequest | undefined {
  const lists = [report.combinations, report.letters, report.words, report.symbols];
  const listed = lists.flatMap(({ spots }) => spots);
  const kind = PRACTISED_FIRST.find((what) => listed.some((spot) => spot.what === what));
  return practiceOf(listed.filter(({ what }) => what === kind));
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
