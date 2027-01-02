import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import type { KeyboardChoice } from "../../../shared/keyboard";
import { COURSES } from "../model/fake-courses";
import { FIRST_COURSE, type LessonChoice } from "../model";
import { CoursesScreen } from "./courses-screen";

const onChoose = vi.fn<KeyboardChoice["onChoose"]>();
const keyboard: KeyboardChoice = { keyboard: "standard", layout: "colemak", onChoose };

function show(courses = COURSES) {
  const onStart = vi.fn<(lesson: LessonChoice) => void>();
  function Choosing() {
    const [choice, setChoice] = useState(FIRST_COURSE);
    return <CoursesScreen {...{ choice, onStart, keyboard }} courses={courses.courses} onChange={setChoice} />;
  }
  render(<Choosing />);
  return onStart;
}

const click = (name: string) => userEvent.click(screen.getByRole("button", { name }));
const flip = (name: string) => userEvent.click(screen.getByRole("switch", { name }));
const part = (name: string) =>
  within(screen.getByRole("group", { name }))
    .getAllByRole("button")
    .map(({ textContent }) => textContent);

it("Passed lessons of a course", () => {
  show();

  expect(part("Courses")).toEqual([
    "Letters2 of 9 passed",
    "N-grams0 of 3 passed",
    "Words0 of 2 passed",
    "Numbers0 of 3 passed",
    "Symbols0 of 2 passed",
  ]);
  expect(screen.getByRole("button", { name: "Letters, 2 of 9 passed" })).toHaveAttribute("aria-pressed", "true");
});

it("Course of letters, a begun lesson and a passed one that goes wrong again", () => {
  show();

  expect(part("Home row")).toEqual(["f✓ passed", "drepeat", "astep 3/4", "mixnew"]);
  expect(part("Bottom row")).toEqual(["znew", "bnew", "mixnew"]);
  expect(part("Together")).toEqual(["left handnew", "all lettersnew"]);
});

it("Continue", async () => {
  const onStart = show();

  await click("Continue: a");

  expect(onStart).toHaveBeenCalledExactlyOnceWith({ what: "letters", items: ["a"] });
});

it("Any lesson is open", async () => {
  const onStart = show();
  await click("z, new");
  await click("home row mix, new");

  expect(onStart.mock.calls).toEqual([[{ what: "letters", items: ["z"] }], [{ what: "letters", mix: "home-row" }]]);
});

it("Two letters together", async () => {
  const onStart = show();
  await flip("Pick several");
  expect(screen.getByRole("button", { name: "Start 0 lessons" })).toBeDisabled();
  expect(screen.getByRole("button", { name: "home row mix, new" })).toBeDisabled();
  await click("z, new");
  expect(screen.getByRole("button", { name: "Start 1 lesson" })).toBeEnabled();
  await click("b, new");
  expect(screen.getByRole("button", { name: "b, new" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByText("They take turns, line by line")).toBeVisible();
  expect(onStart).not.toHaveBeenCalled();

  await click("Start 2 lessons");

  expect(onStart).toHaveBeenCalledExactlyOnceWith({ what: "letters", items: ["z", "b"] });
});

it.each(["Numbers, 0 of 3 passed", "Symbols, 0 of 2 passed"])("No switch for numbers: %s", async (course) => {
  show();
  await flip("Capitals");

  await click(course);

  expect(screen.queryByRole("switch", { name: "Capitals" })).toBeNull();
  await click("Letters, 2 of 9 passed");
  expect(screen.getByRole("switch", { name: "Capitals" })).toBeChecked();
});

it("words have no single lessons to pick", async () => {
  show();
  await click("Words, 0 of 2 passed");

  expect(screen.queryByRole("switch", { name: "Pick several" })).toBeNull();
  expect(screen.getByRole("button", { name: "Continue: short words" })).toBeVisible();
});

it("All passed: without a next lesson there is no button for it", async () => {
  show();
  await click("Numbers, 0 of 3 passed");

  expect(screen.queryByRole("button", { name: /^Continue/u })).toBeNull();
  expect(screen.getByText("Click any lesson")).toBeVisible();
});

it("waits for the courses", () => {
  render(
    <CoursesScreen {...{ keyboard }} choice={FIRST_COURSE} courses={undefined} onChange={vi.fn()} onStart={vi.fn()} />,
  );

  expect(screen.queryByRole("button")).toBeNull();
  expect(screen.queryByRole("radiogroup")).toBeNull();
});

it("The lessons of words are equally wide", async () => {
  show();
  await click("Words, 0 of 2 passed");

  const tiles = within(screen.getByRole("group", { name: "Words" })).getAllByRole("button");

  expect(tiles.map((tile) => tile.style.gridColumn)).toEqual(["", ""]);
});

it("The letters have a choice of the layout", async () => {
  show();
  const layouts = within(screen.getByRole("radiogroup", { name: "Layout" })).getAllByRole("radio");

  expect(layouts.map((layout) => layout.parentElement?.textContent)).toEqual([
    "QWERTY",
    "Colemak",
    "Colemak-DH",
    "Dvorak",
  ]);
  expect(screen.getByRole("radio", { name: "Colemak" })).toBeChecked();
  await userEvent.click(screen.getByRole("radio", { name: "Dvorak" }));
  expect(onChoose).toHaveBeenCalledExactlyOnceWith({ layout: "dvorak" });
});

it.each(["N-grams, 0 of 3", "Words, 0 of 2", "Numbers, 0 of 3", "Symbols, 0 of 2"])(
  "No layout for other courses: %s",
  async (course) => {
    show();

    await click(`${course} passed`);

    expect(screen.queryByRole("radiogroup", { name: "Layout" })).toBeNull();
  },
);
