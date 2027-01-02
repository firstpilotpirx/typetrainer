import type {
  LadderStartRequest,
  LayoutRequest,
  MistakeWishRequest,
  LadderSpotRequest,
  PracticeKindRequest,
} from "../../../shared/api";

/** Which mistakes practice by steps trains: the worst of a kind, picked anew for every text, or these. */
export type StepsWish = { readonly of: MistakeWishRequest } | { readonly spots: readonly LadderSpotRequest[] };

/** A lesson: single items together, or the mix of a group by its id. */
export type LessonWish = { readonly what: PracticeKindRequest; readonly capitals: boolean } & (
  { readonly items: readonly string[] } | { readonly mix: string }
);

/** What the user wants to type; a normal test when both are missing. */
export interface Wish {
  readonly lesson: LessonWish | undefined;
  readonly steps: StepsWish | undefined;
}

/** The layout of the user, which goes with every wish for letters. */
export interface InLayout {
  readonly layout: LayoutRequest;
}

/** A text the trainer made. */
export interface NewTest {
  readonly id: string;
  readonly seconds: number;
  readonly words: readonly string[];
  /** What is trained and the first lines of practice by steps or of a lesson. */
  readonly steps?: LadderStartRequest;
}
