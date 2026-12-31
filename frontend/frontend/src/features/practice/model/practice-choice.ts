import type { MistakeWishRequest, PracticeKindRequest, PracticeRequest } from "../../../shared/api";

/** Full practice of anything, or practice of the user's mistakes. */
export type PracticeMode = "full" | "mistakes";

/** What the user chose to train; the choice of each mode stays while the other one is open. */
export interface PracticeChoice {
  readonly mode: PracticeMode;
  /** Whose worst mistakes the trainer picks. */
  readonly of: MistakeWishRequest;
  readonly what: PracticeKindRequest;
  /** The id of the group. */
  readonly group: string;
  /** The single items in the order chosen; none for the whole group. */
  readonly chosen: readonly string[];
  /** The switch for capital letters; it stays as it is while numbers and symbols are chosen. */
  readonly capitals: boolean;
}

export const FIRST_CHOICE: PracticeChoice = {
  mode: "full",
  of: "all",
  what: "letters",
  group: "all",
  chosen: [],
  capitals: false,
};

const FEWEST_LETTERS = "2";

export function chooseKind(choice: PracticeChoice, what: PracticeKindRequest): PracticeChoice {
  return { ...choice, what, group: what === "combinations" ? FEWEST_LETTERS : "all", chosen: [] };
}

export function chooseGroup(choice: PracticeChoice, group: string): PracticeChoice {
  return { ...choice, group, chosen: [] };
}

/** Chooses a single item, or takes it out again. */
export function toggleItem(choice: PracticeChoice, item: string): PracticeChoice {
  const { chosen } = choice;
  return { ...choice, chosen: chosen.includes(item) ? chosen.filter((held) => held !== item) : [...chosen, item] };
}

/** Whether a word of this kind can begin with a capital letter. */
export function hasCapitals(what: PracticeKindRequest): boolean {
  return what !== "numbers" && what !== "symbols";
}

/** The choice of full practice as the trainer takes it. */
export function practiceRequest({ what, group, chosen, capitals }: PracticeChoice): PracticeRequest {
  return { what, group, chosen: [...chosen], capitals: capitals && hasCapitals(what) };
}
