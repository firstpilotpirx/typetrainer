import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { type ChosenKeyboard, MarkedKeyboard } from ".";

interface Shown extends Partial<ChosenKeyboard> {
  readonly next?: string;
  readonly held?: readonly (readonly [string, boolean])[];
}

const NO_KEYS = /^This keyboard has no key for “(.+)”\.$/u;

/** Draws the keyboard and tells its marked keys: the sign, its part and its mark, and the sign without a key. */
function show({ keyboard = "standard", layout = "qwerty", next, held = [] }: Shown) {
  const { unmount } = render(<MarkedKeyboard choice={{ keyboard, layout }} next={next} held={new Map(held)} />);
  const keys = [...screen.getByRole("region", { name: "Keyboard" }).querySelectorAll("span")];
  const textOf = ({ textContent }: Element) => textContent;
  const seen = {
    next: keys.filter((key) => key.getAttribute("aria-current") === "true").map(textOf),
    right: keys.filter((key) => key.dataset["held"] === "right").map(textOf),
    wrong: keys.filter((key) => key.dataset["held"] === "wrong").map(textOf),
    missing: NO_KEYS.exec(screen.getByRole("paragraph").textContent)?.[1],
  };
  unmount();
  return seen;
}

const nextOf = (next: string, shown: Shown = {}) => show({ ...shown, next }).next;

/** In which part of a split keyboard, or how far right on a whole one, the marked Shift stands. */
function shiftOf(next: string, keyboard: ChosenKeyboard["keyboard"] = "totem") {
  const { unmount } = render(
    <MarkedKeyboard choice={{ keyboard, layout: "qwerty" }} next={next} held={new Map<string, boolean>()} />,
  );
  const shifts = screen.getAllByText("⇧");
  const at = shifts.findIndex((shift) => shift.getAttribute("aria-current") === "true");
  unmount();
  return at === 0 ? "left" : "right";
}

it("nothing is marked while nothing is next and nothing is held", () => {
  expect(show({})).toEqual({ next: [], right: [], wrong: [], missing: undefined });
});

it("the next letter, the space and Enter", () => {
  expect(nextOf("h")).toEqual(["h"]);
  expect(nextOf(" ")).toEqual(["␣"]);
  expect(nextOf("↵")).toEqual(["↵"]);
  expect(nextOf("↵", { keyboard: "ferris_sweep", layout: "dvorak" })).toEqual(["↵"]);
});

it("Capital letter", () => {
  expect(nextOf("B")).toEqual(["b", "⇧"]);
});

it("Symbol with Shift", () => {
  expect(nextOf("?")).toEqual(["⇧", "/"]);
  expect(nextOf("?", { layout: "dvorak" })).toEqual(["/", "⇧"]);
});

it("Shift of the other hand", () => {
  for (const keyboard of ["standard", "totem", "corne_3x6"] as const) {
    expect(Array.from("TGB", (sign) => shiftOf(sign, keyboard))).toEqual(["right", "right", "right"]);
    expect(Array.from("YHN?", (sign) => shiftOf(sign, keyboard))).toEqual(["left", "left", "left", "left"]);
  }
  expect([shiftOf("%", "standard"), shiftOf("^", "standard")]).toEqual(["right", "left"]);
});

it("the only Shift of a keyboard is marked for both hands", () => {
  expect(nextOf("T", { keyboard: "planck" })).toEqual(["t", "⇧"]);
  expect(nextOf("Y", { keyboard: "planck" })).toEqual(["y", "⇧"]);
});

it("Sign without a key", () => {
  expect(show({ keyboard: "totem", next: "7" })).toEqual({ next: [], right: [], wrong: [], missing: "7" });
  expect(show({ keyboard: "totem", next: "&" })).toEqual({ next: [], right: [], wrong: [], missing: "&" });
  expect(show({ next: "É" }).missing).toBe("É");
});

it.each(["qwerty", "colemak", "colemak_dh", "dvorak"] as const)("Every sign on the standard keyboard: %s", (layout) => {
  for (const sign of "1234567890.,;:!?'\"-()[]{}<>@#$%&*_+=/\\|~^`") {
    const { next, missing } = show({ layout, next: sign });
    expect([sign, next.length > 0, missing]).toEqual([sign, true, undefined]);
  }
});

it("held keys are right or wrong and cover the mark of the next one", () => {
  expect(show({ next: "h", held: [["t", true]] })).toMatchObject({ next: ["h"], right: ["t"], wrong: [] });
  expect(show({ next: "t", held: [["r", false]] })).toMatchObject({ next: ["t"], right: [], wrong: ["r"] });
  const both = [
    ["h", true],
    ["?", false],
  ] as const;
  expect(show({ next: "h", held: both })).toMatchObject({ next: [], right: ["h"], wrong: ["/"] });
});

it("a held Backspace, space and Shift have a key, another one has none", () => {
  const held = [
    ["Backspace", true],
    [" ", true],
    ["ShiftRight", true],
    ["Other", false],
  ] as const;

  const { right, wrong } = show({ held });

  expect([right, wrong]).toEqual([["⌫", "⇧", "␣"], []]);
});

/** The signs of the picture in their order, with the held key in brackets. */
function rowsWith(held: string, layout: ChosenKeyboard["layout"] = "qwerty") {
  const { unmount } = render(
    <MarkedKeyboard choice={{ keyboard: "standard", layout }} held={new Map([[held, true]])} />,
  );
  const keys = [...screen.getByRole("region", { name: "Keyboard" }).querySelectorAll("span")];
  const signs = keys
    .map((key) => (key.dataset["held"] === "right" ? `[${key.textContent}]` : key.textContent))
    .join("");
  unmount();
  return signs;
}

it("Another layout on the computer", () => {
  expect(rowsWith("s", "colemak")).toContain("ar[s]tdhneio");
  expect(rowsWith("s")).toContain("a[s]dfghjkl");
});

it("a held Shift is marked on its own side", () => {
  expect(rowsWith("ShiftLeft")).toContain("[⇧]zxcvbnm,./⇧");
  expect(rowsWith("ShiftRight")).toContain("⇧zxcvbnm,./[⇧]");
});
