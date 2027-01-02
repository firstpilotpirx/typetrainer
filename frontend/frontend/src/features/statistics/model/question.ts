import type {
  PeriodRequest,
  SpotKindRequest,
  SpotStatisticsResponse,
  StatisticsKindRequest,
  StatisticsResponse,
  TestListResponse,
} from "../../../shared/api";

export const VIEWS = [
  ["typing", "Typing"],
  ["weak", "Weak spots"],
  ["history", "History"],
] as const;

/** One of the three views of the page. */
type View = (typeof VIEWS)[number][0];

export const PERIODS = [
  ["day", "Day"],
  ["week", "Week"],
  ["month", "Month"],
  ["year", "Year"],
  ["all", "All time"],
] as const;

export const KINDS = [
  ["tests", "Tests"],
  ["practice", "Practice"],
] as const;

/** One letter, combination or word whose numbers are shown instead of those of the whole typing. */
export interface PickedSpot {
  readonly what: SpotKindRequest;
  readonly name: string;
}

/** What the user wants to see. */
export interface Question {
  readonly period: PeriodRequest;
  readonly of: StatisticsKindRequest;
  readonly spot: PickedSpot | undefined;
}

/** Everything the user chose in the statistics. */
export interface StatisticsChoice extends Omit<Question, "spot"> {
  readonly view: View;
  readonly spot?: PickedSpot | undefined;
  /** The label of the shown number. */
  readonly measure: string;
  /** The shown kind of weak spots and the picked one. */
  readonly weakKind: SpotKindRequest;
  readonly weakSpot?: PickedSpot | undefined;
}

export const FIRST_CHOICE: StatisticsChoice = {
  view: "typing",
  period: "month",
  of: "tests",
  measure: "Speed",
  weakKind: "letters",
};

/** The answer to a question. */
export interface Counted {
  readonly question: Question;
  readonly statistics: StatisticsResponse;
  /** The numbers and the points of the picked spot, or of the whole typing. */
  readonly progress: SpotStatisticsResponse;
}

/** The tests or the practices of a period. */
export interface CountedTests {
  readonly of: StatisticsKindRequest;
  readonly tests: TestListResponse;
}
