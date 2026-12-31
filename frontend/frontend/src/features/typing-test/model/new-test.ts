import type { LadderStartRequest, MistakeWishRequest, LadderSpotRequest, PracticeRequest } from "../../../shared/api";

/** Which mistakes practice by steps trains: the worst of a kind, picked anew for every text, or these. */
export type StepsWish = { readonly of: MistakeWishRequest } | { readonly spots: readonly LadderSpotRequest[] };

/** What the user wants to type; a normal test when both are missing. */
export interface Wish {
  readonly practice: PracticeRequest | undefined;
  readonly steps: StepsWish | undefined;
}

/** A text the trainer made. */
export interface NewTest {
  readonly id: string;
  readonly seconds: number;
  readonly words: readonly string[];
  /** The mistakes and the first lines of practice by steps. */
  readonly steps?: LadderStartRequest;
}
