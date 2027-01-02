import { afterEach, expect, it, vi } from "vitest";
import { type KeptPlace, keepPlace, takeKeptPlace } from "./kept-place";

const KEY = "typetrainer.kept-place.1";
const place: KeptPlace = {
  place: "courses",
  typing: {
    lesson: { what: "words", mix: "top", capitals: true },
    resting: false,
    lengths: { test: 30, steps: 90 },
    layout: "dvorak",
  },
  courses: { what: "words", capitals: true },
  repeat: "symbols",
  statistics: { view: "weak", period: "year", of: "practice", measure: "Accuracy", weakKind: "words" },
};

afterEach(() => {
  vi.restoreAllMocks();
  sessionStorage.clear();
});

it("gives back once what was kept", () => {
  keepPlace(place);

  expect(takeKeptPlace()).toEqual(place);
  expect(takeKeptPlace()).toBeUndefined();
  expect(sessionStorage).toHaveLength(0);
});

it.each([{ of: "letters" }, { spots: [{ what: "letters", name: "b" }] }] as const)(
  "gives back the practice %o",
  (steps) => {
    const practice: KeptPlace = { ...place, place: "repeat", typing: { ...place.typing, lesson: undefined, steps } };
    keepPlace(practice);

    expect(takeKeptPlace()).toEqual(practice);
  },
);

it.each([
  ["no text of a place", "{"],
  ["an unknown place", JSON.stringify({ ...place, place: "settings" })],
  ["a field it does not know", JSON.stringify({ ...place, more: 1 })],
])("skips %s and deletes it", (_, text) => {
  sessionStorage.setItem(KEY, text);

  expect(takeKeptPlace()).toBeUndefined();
  expect(sessionStorage).toHaveLength(0);
});

it("leaves another form alone", () => {
  sessionStorage.setItem("typetrainer.kept-place.0", JSON.stringify(place));

  expect(takeKeptPlace()).toBeUndefined();
});

it("goes on when the browser keeps nothing", () => {
  const refuse = () => {
    throw new DOMException("no room", "QuotaExceededError");
  };
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(refuse);
  vi.spyOn(Storage.prototype, "getItem").mockImplementation(refuse);

  expect(() => {
    keepPlace(place);
  }).not.toThrow();
  expect(takeKeptPlace()).toBeUndefined();
});

it("gives back a place that was kept before it named a layout", () => {
  const older: KeptPlace = { ...place, typing: { ...place.typing, layout: undefined } };
  keepPlace(older);

  expect(takeKeptPlace()).toEqual(older);
});
