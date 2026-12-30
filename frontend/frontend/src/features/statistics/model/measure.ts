import type { FiguresResponse, PeriodRequest, StatisticsKindRequest } from "../../../shared/api";

/** One of the three numbers. */
export interface Measure {
  readonly label: string;
  readonly unit: string;
  readonly of: (figures: FiguresResponse) => number | undefined;
}

export const MEASURES = [
  { label: "Speed", unit: "wpm", of: ({ speed }) => speed },
  { label: "Accuracy", unit: "%", of: ({ accuracy }) => accuracy },
  { label: "Consistency", unit: "%", of: ({ consistency }) => consistency },
] as const satisfies readonly Measure[];

/** The difference from the period before, told by the rounded numbers; empty without one to compare with. */
export function changeText(period: PeriodRequest, now: number | undefined, before: number | undefined): string {
  if (period === "all") return "since the first test";
  if (now === undefined || before === undefined) return "";
  const change = Math.round(now) - Math.round(before);
  const last = period === "day" ? "yesterday" : `last ${period}`;
  return `${change > 0 ? "+" : ""}${String(change)} since ${last}`;
}

export function countText(of: StatisticsKindRequest, count: number): string {
  return `${String(count)} ${of === "tests" ? "test" : "exercise"}${count === 1 ? "" : "s"}`;
}
