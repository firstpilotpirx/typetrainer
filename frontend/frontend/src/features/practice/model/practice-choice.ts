import type { PracticeKindRequest, PracticeRequest, PracticeWayRequest } from "../../../shared/api";

/** What the user chose to train. */
export interface PracticeChoice {
  readonly what: PracticeKindRequest;
  /** The id of the group. */
  readonly group: string;
  /** Who picks what is trained: the user or the user's mistakes. */
  readonly by: PracticeWayRequest;
  /** The single items in the order chosen, for random practice; none for the whole group. */
  readonly chosen: readonly string[];
  /** The switch for capital letters; it stays as it is while numbers and symbols are chosen. */
  readonly capitals: boolean;
}

export const FIRST_CHOICE: PracticeChoice = {
  what: "letters",
  group: "all",
  by: "random",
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

/** The choice as the trainer takes it. */
export function practiceRequest({ what, group, by, chosen, capitals }: PracticeChoice): PracticeRequest {
  const wish = { what, group, chosen: [...chosen], capitals: capitals && hasCapitals(what) };
  return by === "random" ? wish : { ...wish, chosen: [], by };
}
