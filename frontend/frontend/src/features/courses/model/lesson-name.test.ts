import { expect, it } from "vitest";
import { lesson } from "./fake-courses";
import { lessonLabel, lessonName, partTitle, stateText, wishName } from "./lesson-name";

it.each([
  ["letters", "home-row", "Home row"],
  ["letters", "together", "Together"],
  ["combinations", "2", "2 letters"],
  ["words", "words", "Words"],
  ["numbers", "numbers", "Digits"],
  ["symbols", "brackets", "Brackets"],
] as const)("the part %s %s has the title %s", (what, part, title) => {
  expect(partTitle(what, part)).toBe(title);
});

it.each([
  ["letters", "home-row", "home-row", "mix", "home row mix"],
  ["letters", "together", "left-hand", "left hand", "left hand mix"],
  ["letters", "together", "all", "all letters", "all letters"],
  ["combinations", "3", "3", "mix", "3 letters mix"],
  ["words", "words", "short", "short", "short words"],
  ["numbers", "numbers", "all", "all digits", "all digits"],
  ["symbols", "together", "all", "all symbols", "all symbols"],
] as const)("the mix of %s in the part %s, %s, shows %s and is called %s", (what, part, name, label, whole) => {
  const mix = lesson(name, { mix: true });
  expect(lessonLabel(what, part, mix)).toBe(label);
  expect(lessonName(what, mix)).toBe(whole);
  expect(wishName({ what, mix: name })).toBe(whole);
});

it("a lesson of one item has its name", () => {
  expect(lessonLabel("letters", "home-row", lesson("f"))).toBe("f");
  expect(lessonName("combinations", lesson("th"))).toBe("th");
  expect(wishName({ what: "letters", items: ["r", "b"] })).toBe("r b");
});

it.each([
  [{ state: "new" }, "new"],
  [{ state: "begun", step: "words" }, "step 3/4"],
  [{ state: "passed" }, "✓ passed"],
  [{ state: "repeat" }, "repeat"],
] as const)("the state %o is shown as %s", (state, text) => {
  expect(stateText(lesson("a", state))).toBe(text);
});
