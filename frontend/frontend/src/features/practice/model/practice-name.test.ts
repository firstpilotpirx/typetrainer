import { expect, it } from "vitest";
import { groupLabel, practiceName } from "./practice-name";

it.each([
  ["letters", "all", "All", "all letters"],
  ["letters", "home-row", "Home row", "home row"],
  ["combinations", "3", "3 letters", "combinations of 3 letters"],
  ["words", "all", "All", "all words"],
  ["words", "short", "Short", "short words"],
  ["numbers", "all", "All", "all numbers"],
  ["numbers", "left-hand", "Left hand", "numbers of the left hand"],
  ["symbols", "all", "All", "all symbols"],
  ["symbols", "brackets", "Brackets", "brackets"],
] as const)("the group %s %s is offered as %s and trained as %s", (what, group, label, name) => {
  expect(groupLabel(what, group)).toBe(label);
  expect(practiceName({ what, group, chosen: [], capitals: false })).toBe(name);
});

it("names the single items", () => {
  expect(practiceName({ what: "letters", group: "all", chosen: ["r", "b"], capitals: false })).toBe("r b");
});
