import { expect, it } from "vitest";
import { chooseGroup, chooseKind, FIRST_CHOICE, practiceRequest, toggleItem } from "./practice-choice";

it("starts with all letters and no capitals", () => {
  expect(practiceRequest(FIRST_CHOICE)).toEqual({ what: "letters", group: "all", chosen: [], capitals: false });
});

it("asks for the mistakes of a group without single items, which random practice gets back", () => {
  const picked = toggleItem(FIRST_CHOICE, "r");
  const byMistakes = { ...picked, by: "mistakes" } as const;

  expect(practiceRequest(byMistakes)).toEqual({
    what: "letters",
    group: "all",
    chosen: [],
    capitals: false,
    by: "mistakes",
  });
  expect(practiceRequest({ ...byMistakes, by: "random" }).chosen).toEqual(["r"]);
  expect(chooseGroup(chooseKind(byMistakes, "words"), "long")).toMatchObject({ by: "mistakes", group: "long" });
});

it("another kind begins with its first group and nothing chosen", () => {
  const letters = toggleItem(chooseGroup(FIRST_CHOICE, "home-row"), "a");

  expect(chooseKind(letters, "words")).toMatchObject({ group: "all", chosen: [] });
  expect(chooseKind(letters, "combinations")).toMatchObject({ group: "2", chosen: [] });
});

it("another group forgets the single items", () => {
  expect(chooseGroup(toggleItem(FIRST_CHOICE, "r"), "top-row")).toMatchObject({ group: "top-row", chosen: [] });
});

it("a second click takes an item out again", () => {
  const both = toggleItem(toggleItem(FIRST_CHOICE, "r"), "b");

  expect(both.chosen).toEqual(["r", "b"]);
  expect(toggleItem(both, "r").chosen).toEqual(["b"]);
});

it("No capitals for numbers and symbols: they are asked for without, and letters keep the switch", () => {
  const letters = { ...FIRST_CHOICE, capitals: true };

  expect(practiceRequest(chooseKind(letters, "numbers")).capitals).toBe(false);
  expect(practiceRequest(chooseKind(letters, "symbols")).capitals).toBe(false);
  expect(practiceRequest(chooseKind(chooseKind(letters, "symbols"), "words")).capitals).toBe(true);
});
