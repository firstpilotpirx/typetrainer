import * as zod from "zod/mini";
import { takeText, keepText } from "../features/tab-memory";
import {
  LadderSpotRequest,
  LayoutRequest,
  MistakeWishRequest,
  PeriodRequest,
  PracticeKindRequest,
  SpotKindRequest,
  StatisticsKindRequest,
} from "../shared/api";

/** Another form of what is kept takes the next number: an older or newer page skips it. */
const NAME = "typetrainer.kept-place.1";

const lessonWish = { what: PracticeKindRequest, capitals: zod.boolean() };
const pickedSpot = zod.optional(zod.strictObject({ what: SpotKindRequest, name: zod.string() }));

/** Where the user is on the page and what they chose; nothing of what they typed. */
const KeptPlace = zod.strictObject({
  place: zod.enum(["test", "courses", "repeat", "statistics"]),
  typing: zod.strictObject({
    lesson: zod.optional(
      zod.union([
        zod.strictObject({ ...lessonWish, items: zod.array(zod.string()) }),
        zod.strictObject({ ...lessonWish, mix: zod.string() }),
      ]),
    ),
    steps: zod.optional(
      zod.union([
        zod.strictObject({ of: MistakeWishRequest }),
        zod.strictObject({ spots: zod.array(LadderSpotRequest) }),
      ]),
    ),
    resting: zod.boolean(),
    lengths: zod.strictObject({ test: zod.number(), steps: zod.number() }),
    layout: zod.optional(LayoutRequest),
  }),
  courses: zod.strictObject({ ...lessonWish, picked: zod.optional(zod.array(zod.string())) }),
  repeat: MistakeWishRequest,
  statistics: zod.strictObject({
    view: zod.enum(["typing", "weak", "history"]),
    period: PeriodRequest,
    of: StatisticsKindRequest,
    spot: pickedSpot,
    measure: zod.string(),
    weakKind: SpotKindRequest,
    weakSpot: pickedSpot,
  }),
});

type Readable<Value> = Value extends object ? { readonly [Key in keyof Value]: Readable<Value[Key]> } : Value;
export type KeptPlace = Readable<zod.infer<typeof KeptPlace>>;

/** Keeps the place over a reload of the page. */
export function keepPlace(place: KeptPlace): void {
  keepText(NAME, JSON.stringify(place));
}

function parsed(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

/** The place kept before a reload, once. */
export function takeKeptPlace(): KeptPlace | undefined {
  return KeptPlace.safeParse(parsed(takeText(NAME) ?? "")).data;
}
