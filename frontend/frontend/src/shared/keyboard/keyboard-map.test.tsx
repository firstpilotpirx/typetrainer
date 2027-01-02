import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import type { SpotRowResponse } from "../api";
import { type KeyboardChoice, KeyboardMap } from ".";

const row = (name: string, right: number, speed?: number): SpotRowResponse => ({
  name,
  right,
  ...(speed !== undefined && { speed }),
});
const ALPHABET = Array.from("abcdefghijklmnopqrstuvwxyz", (name) => row(name, 97, 50));

type Shape = Pick<KeyboardChoice, "keyboard" | "layout">;

interface Shown extends Partial<Shape> {
  readonly letters?: readonly SpotRowResponse[];
  readonly picked?: string;
}

function show({ letters = ALPHABET, picked, keyboard = "standard", layout = "qwerty" }: Shown = {}) {
  const onPick = vi.fn<(name: string) => void>();
  function Kept() {
    const [shape, setShape] = useState<Shape>({ keyboard, layout });
    const onChoose: KeyboardChoice["onChoose"] = (change) => {
      setShape({ keyboard: change.keyboard ?? shape.keyboard, layout: change.layout ?? shape.layout });
    };
    return <KeyboardMap letters={letters} choice={{ ...shape, onChoose }} hint="" picked={picked} onPick={onPick} />;
  }
  render(<Kept />);
  return onPick;
}

const board = () => screen.getByRole("region", { name: "Keyboard" });
const choose = (name: string) => userEvent.click(within(board()).getByRole("radio", { name }));
const chooseKeyboard = (name: string) => userEvent.selectOptions(screen.getByRole("combobox"), name);
const key = (name: string) => within(board()).getByRole("button", { name: (label) => label.startsWith(`${name}: `) });
/** The keys with letters in a part of the picture, row by row. */
const lettersOf = (part: string) =>
  within(screen.getByRole("group", { name: part }))
    .getAllByRole("button")
    .map(({ textContent }) => textContent.slice(0, 1))
    .join("");
/** The signs of all keys in a part of the picture, row by row. */
const signsOf = (part: string) =>
  [...screen.getByRole("group", { name: part }).querySelectorAll("button, span:not(button *)")]
    .map(({ textContent }) => textContent.slice(0, 1))
    .join("");
/** How much of the danger colour a key has. */
const redness = (name: string) => Number(/ (\d+)%/u.exec(key(name).style.background)?.[1]);

it("Dactyl with Colemak", async () => {
  show();
  await chooseKeyboard("Dactyl 3×5");
  await choose("Colemak");

  expect(lettersOf("Left half")).toMatch(/^qwfpg/u);
  expect(lettersOf("Right half")).toMatch(/^jluy/u);
  expect(screen.getByRole("combobox", { name: "Keyboard" })).toHaveDisplayValue("Dactyl 3×5");
  expect(screen.getByRole("radio", { name: "Colemak" })).toBeChecked();
});

it("Colemak-DH", async () => {
  show({ keyboard: "dactyl_3x5", layout: "colemak" });
  expect(lettersOf("Left half")).toBe("qwfpgarstdzxcvb");
  expect(lettersOf("Right half")).toBe("jluyhneiokm");

  await choose("Colemak-DH");

  expect(lettersOf("Left half")).toBe("qwfpbarstgzxcdv");
  expect(lettersOf("Right half")).toBe("jluymneiokh");
});

it("Dvorak", async () => {
  show();
  await chooseKeyboard("Dactyl 3×5");
  await choose("Dvorak");

  expect(signsOf("Left half")).toBe("',.pyaoeui;qjkx⇧␣");
  expect(signsOf("Right half")).toBe("fgcrldhtnsbmwvz↵⇧");
});

const keysOf = (part: string) => [
  ...screen.getByRole("group", { name: part }).querySelectorAll("button, span:not(button *)"),
];
/** How far right a key stands in its part. */
const leftOf = (element: Element | null | undefined) =>
  Number.parseFloat(element instanceof HTMLElement ? element.style.left : "");

it("Totem", async () => {
  show({ letters: [row("t", 97)] });

  await chooseKeyboard("Totem");

  expect(signsOf("Left half")).toBe("qwertasdfgzxcvb⇧␣");
  expect(signsOf("Right half")).toBe("yuiophjkl;nm,./↵⇧");
  const left = keysOf("Left half").map(leftOf);
  const right = keysOf("Right half").map(leftOf);
  const [outermost = 0, ...others] = left.toSorted((one, other) => one - other);
  expect([left.length, right.length]).toEqual([15 + 1 + 3, 15 + 1 + 3]);
  expect(others.at(0)).toBeGreaterThan(outermost);
});

it.each([
  ["Totem", 38],
  ["Corne 3×5", 36],
  ["Corne 3×6", 42],
  ["Ferris Sweep", 34],
  ["Lily58", 58],
  ["Sofle", 58],
  ["Kyria", 50],
  ["ErgoDox", 76],
  ["Moonlander", 72],
  ["Planck", 47],
] as const)("Number of keys: %s", async (name, count) => {
  show({ letters: [row("é", 90), row("t", 90)] });

  await chooseKeyboard(name);

  const parts = within(board()).getAllByRole("group");
  expect(parts.flatMap((part) => [...part.querySelectorAll("button, span:not(button *)")])).toHaveLength(count);
});

it("Layout on a new keyboard", async () => {
  show({ keyboard: "planck" });

  await choose("Colemak");

  expect(signsOf("Rows")).toBe("qwfpgjluy;⌫arstdhneio'⇧zxcvbkm,./↵␣");
});

it("Groups of the list", () => {
  show();

  const groups = within(screen.getByRole("combobox")).getAllByRole("group");

  const named = groups.map((group) => [
    group.getAttribute("label"),
    within(group)
      .getAllByRole("option")
      .map(({ textContent }) => textContent),
  ]);
  const split = ["Corne 3×5", "Corne 3×6", "Ferris Sweep", "Lily58", "Sofle", "Kyria", "ErgoDox", "Moonlander"];
  expect(named).toEqual([
    ["Standard", ["Standard"]],
    ["Dactyl", ["Dactyl 3×5", "Dactyl 3×6", "Dactyl 4×6"]],
    ["Split", ["Totem", ...split]],
    ["Ortholinear", ["Planck"]],
  ]);
});

it("Shift without outer columns", async () => {
  show();

  await chooseKeyboard("Ferris Sweep");

  expect(signsOf("Left half").slice(-2)).toBe("⇧␣");
  expect(signsOf("Right half").slice(-2)).toBe("↵⇧");
});

it.each([
  ["qwerty", "`1234567890-=⌫qwertyuiop[]\\asdfghjkl;'↵⇧zxcvbnm,./⇧␣"],
  ["colemak", "`1234567890-=⌫qwfpgjluy;[]\\arstdhneio'↵⇧zxcvbkm,./⇧␣"],
  ["dvorak", "`1234567890[]⌫',.pyfgcrl/=\\aoeuidhtns-↵⇧;qjkxbmwvz⇧␣"],
] as const)("the signs of the rows in %s", (layout, signs) => {
  show({ layout });

  expect(signsOf("Rows")).toBe(signs);
});

it("a standard keyboard has one part, a larger Dactyl more keys", async () => {
  show();
  expect(lettersOf("Rows")).toBe("qwertyuiopasdfghjklzxcvbnm");
  const plain = () =>
    within(board())
      .getAllByRole("group")
      .flatMap((part) => [...part.querySelectorAll("span:not(button *)")]);
  const digits = () => plain().filter(({ textContent }) => /\d/u.test(textContent)).length;

  await chooseKeyboard("Dactyl 3×6");
  expect([plain().length, digits()]).toEqual([4 + 6 + 6, 0]);
  await chooseKeyboard("Dactyl 4×6");

  expect([plain().length, digits()]).toEqual([4 + 6 + 6 + 12, 10]);
});

it("Weakest letter by accuracy", () => {
  show({ letters: [row("b", 86, 40), row("g", 95, 40), row("e", 99, 40), row("d", 98, 40), row("z", 50, 40)] });

  expect(key("b")).toHaveTextContent("b86 %");
  expect(redness("b")).toBe(70);
  expect(redness("z")).toBe(70);
  expect(redness("g")).toBe(18);
  expect([redness("d"), redness("e")]).toEqual([0, 0]);
});

it("Switched to speed", async () => {
  show({ letters: [row("p", 99, 20), row("e", 80, 60), row("o", 99, 30.4), row("n", 99, 49.6), row("q", 99)] });
  expect(redness("p")).toBe(0);

  await choose("Speed");

  expect(key("p")).toHaveTextContent("p20");
  expect(redness("p")).toBe(70);
  expect(redness("e")).toBe(0);
  expect(redness("o")).toBe(34);
  expect(redness("n")).toBe(0);
  expect(key("q")).toHaveTextContent("q–");
  expect(redness("q")).toBe(0);
});

it("letters without any speed stay plain", async () => {
  show({ letters: [row("q", 80)] });

  await choose("Speed");

  expect(redness("q")).toBe(0);
});

it("a letter tells its numbers and is picked by a click", async () => {
  const onPick = show({ letters: [row("r", 88.4, 57.2), row("q", 90)], picked: "q" });

  await userEvent.click(screen.getByRole("button", { name: "r: 88 %, 57 wpm" }));

  expect(onPick.mock.calls).toEqual([["r"]]);
  expect(screen.getByRole("button", { name: "q: 90 %" })).toHaveAttribute("aria-pressed", "true");
  expect(key("r")).toHaveAttribute("aria-pressed", "false");
});

it("Letter with too few samples", async () => {
  const onPick = show({ letters: [row("r", 88, 57)] });

  const q = within(board()).getByText("q");
  await userEvent.click(q);

  expect(q).toHaveTextContent(/^q$/u);
  expect(within(board()).getAllByRole("button")).toEqual([key("r")]);
  expect(key("r")).not.toHaveAttribute("aria-pressed");
  expect(onPick).not.toHaveBeenCalled();
});

it.each([[[]], [[row("é", 90, 40)]]])("Nothing to show yet: %j", (letters) => {
  show({ letters });

  expect(screen.queryByRole("region")).toBeNull();
});
