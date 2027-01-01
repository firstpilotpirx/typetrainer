import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { TestListResponse, WeakKindResponse, WeakProgressResponse } from "../../../shared/api";
import { StatisticsScreen, useStatistics } from ".";

const NO_ROWS = { count: 0, rows: [] };
const NOTHING = { tests: 0, points: [], letters: NO_ROWS, combinations: NO_ROWS, words: NO_ROWS };

const weakPoint = (from: string, weak: number) => ({ from, slot: "two_days", weak }) as const;
const LETTERS: WeakKindResponse = {
  weak: 6,
  learned: 4,
  new: 1,
  judged: true,
  count: 5,
  points: [weakPoint("2026-06-01", 9), weakPoint("2026-06-03", 6)],
  rows: [
    { name: "b", then: 82.4, now: 88, state: "better" },
    { name: "q", then: 90, now: 88.2, state: "worse" },
    { name: "x", then: 93, now: 93, state: "same" },
    { name: "v", then: 94, now: 93.4, state: "new" },
    { name: "r", then: 88, now: 99, state: "learned" },
  ],
};
const NONE_WEAK: WeakKindResponse = { weak: 0, learned: 0, new: 0, judged: true, count: 0, points: [], rows: [] };
const WEAK: WeakProgressResponse = { letters: LETTERS, combinations: NONE_WEAK, words: NONE_WEAK };

const row = (id: string, started: string, mistakes: number, left: number) =>
  ({ test: id, started_at: started, seconds: 60, speed: 48.6, accuracy: 95.2, mistakes, left }) as const;
const TESTS: TestListResponse = {
  count: 3,
  corrections: { mistakes: 1312, corrected: 1190, left: 122, erased: 2046, seconds: 851, share: 7.8 },
  rows: [
    row("t3", "2026-06-30T18:10:00.000+02:00", 6, 1),
    { ...row("t2", "2026-06-29T09:07:00.000+02:00", 11, 0), seconds: 97, speed: 40, accuracy: 90 },
    { ...row("t1", "2026-06-02T08:00:00.000+02:00", 2, 2), seconds: 30, speed: 52, accuracy: 98 },
  ],
};

let answers: Map<string, unknown>;
const fetching = vi.fn<(url: string) => Promise<Response>>();
const onOpenTest = vi.fn();
const weakOf = (period: string) => `/api/statistics/weak?period=${period}`;
const testsOf = (period: string, of = "tests") => `/api/statistics/tests?period=${period}&of=${of}`;

beforeEach(() => {
  answers = new Map<string, unknown>([
    [weakOf("month"), WEAK],
    [testsOf("month"), TESTS],
  ]);
  fetching.mockImplementation((url) => Promise.resolve(Response.json(answers.get(url) ?? NOTHING)));
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});

function Opened() {
  const keyboard = { keyboard: "standard", layout: "qwerty", onChoose: vi.fn() } as const;
  return <StatisticsScreen {...useStatistics(true)} keyboard={keyboard} onOpenTest={onOpenTest} />;
}

const choose = (name: string) => userEvent.click(screen.getByRole("radio", { name }));
const press = async (name: string | RegExp) => userEvent.click(await screen.findByRole("button", { name }));
const tile = (name: string) =>
  screen.findByRole("button", { name: (text) => text.startsWith(name) && /\d/u.test(text) });
const chart = () => screen.getByRole("img");
const rowsOf = (name: string) =>
  within(screen.getByRole("table", { name }))
    .getAllByRole("row")
    .slice(1)
    .map(({ textContent }) => textContent);
const asked = () => fetching.mock.calls.map(([url]) => url);

async function openView(name: "Weak spots" | "History") {
  render(<Opened />);
  await choose(name);
}

it("opens with the typing", () => {
  render(<Opened />);

  expect(screen.getByRole("radio", { name: "Typing" })).toBeChecked();
  expect(asked()).toEqual(["/api/statistics?period=month&of=tests"]);
});

it("Period stays", async () => {
  answers.set(weakOf("week"), { ...WEAK, letters: { ...LETTERS, weak: 3 } });
  render(<Opened />);
  await choose("Week");

  await choose("Weak spots");

  expect(await tile("Letters")).toHaveTextContent("3weak now");
  expect(screen.getByRole("radio", { name: "Week" })).toBeChecked();
  expect(screen.getByText(/^Then: when the week began\./u)).toBeVisible();
});

it("No choice of practice for the weak spots", async () => {
  await openView("Weak spots");
  await tile("Letters");

  expect(screen.queryByRole("radio", { name: "Practice" })).toBeNull();
  await choose("History");
  expect(screen.getByRole("radio", { name: "Practice" })).toBeVisible();
});

it("Counts of the month", async () => {
  await openView("Weak spots");

  expect(await tile("Letters")).toHaveTextContent("Letters6weak now✓ 4 learned+ 1 new");
  expect(await tile("Letters")).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("heading", { name: "Weak letters" })).toBeVisible();
  expect(chart()).toHaveAccessibleName("Weak letters, Jun 1: 9 weak, Jun 3: 6 weak");
  expect(rowsOf("Weak letters")).toEqual([
    "b82 %88 %↑ Better",
    "q90 %88 %↓ Worse",
    "x93 %93 %= Same",
    "v94 %93 %+ New",
    "r88 %99 %✓ Learned",
  ]);
  expect(screen.getByText("✓ Learned")).toHaveClass("text-success");
  expect(screen.getByText("↓ Worse")).toHaveClass("text-danger");
});

it("sorts the weak spots by every column", async () => {
  await openView("Weak spots");
  await tile("Letters");
  const firstAfter = async (name: string) => {
    await press(name);
    return rowsOf("Weak letters")[0]?.slice(0, 1);
  };

  expect(await firstAfter("Right then")).toBe("b");
  expect(await firstAfter("Right then")).toBe("v");
  expect(await firstAfter("Right now")).toBe("b");
  expect(await firstAfter("Letter")).toBe("b");
  expect(await firstAfter("Progress")).toBe("v");
  expect(await firstAfter("Progress")).toBe("r");
});

it("More weak spots than fit", async () => {
  const rows = Array.from({ length: 200 }, (_, at) => ({ name: `c${String(at)}`, then: 80, now: 81, state: "better" }));
  answers.set(weakOf("year"), { ...WEAK, combinations: { ...LETTERS, count: 250, rows } });
  await openView("Weak spots");
  await choose("Year");

  await userEvent.click(await tile("Combinations"));

  expect(await screen.findByText("The first 200 of 250.")).toBeVisible();
  expect(rowsOf("Weak combinations")).toHaveLength(200);
});

const SPOT_B = "/api/statistics/weak/spot?period=month&what=letters&name=b";
const ofB = { points: [{ from: "2026-06-03", slot: "two_days", right: 83.6 }] };

it("One letter", async () => {
  answers.set(SPOT_B, ofB);
  await openView("Weak spots");

  await press("b");

  expect(await screen.findByRole("heading", { name: /^Right ?b$/u })).toBeVisible();
  expect(chart()).toHaveAccessibleName("Right b, Jun 3: 84 %");
  expect(screen.getByRole("button", { name: "b" })).toHaveAttribute("aria-pressed", "true");
  expect(asked().filter((url) => url === weakOf("month"))).toHaveLength(1);
});

it("Back to all", async () => {
  answers.set(SPOT_B, ofB);
  await openView("Weak spots");
  await press("b");

  await press("All weak letters");

  expect(screen.getByRole("heading", { name: "Weak letters" })).toBeVisible();
  expect(chart()).toHaveAccessibleName(/^Weak letters, /u);
  expect(screen.getByRole("button", { name: "b" })).toHaveAttribute("aria-pressed", "false");
});

it("another kind shows the number of its weak ones again", async () => {
  answers.set(SPOT_B, ofB);
  answers.set(weakOf("month"), { ...WEAK, words: { ...LETTERS, points: [weakPoint("2026-06-01", 2)] } });
  await openView("Weak spots");
  await press("b");
  await screen.findByRole("heading", { name: /^Right ?b$/u });

  await userEvent.click(await tile("Words"));

  expect(chart()).toHaveAccessibleName("Weak words, Jun 1: 2 weak");
});

it("says when the picked letter was not typed in another period", async () => {
  answers.set(SPOT_B, ofB);
  answers.set(weakOf("day"), WEAK);
  answers.set(SPOT_B.replace("month", "day"), { points: [] });
  await openView("Weak spots");
  await press("b");

  await choose("Day");

  expect(await screen.findByText("Nothing about b in this period.")).toBeVisible();
  expect(screen.queryByRole("img")).toBeNull();
});

it("No weak words", async () => {
  answers.set(weakOf("week"), WEAK);
  await openView("Weak spots");
  await choose("Week");

  await userEvent.click(await tile("Words"));

  expect(screen.getByText("No word was weak in this period.")).toBeVisible();
  expect(screen.queryByRole("table")).toBeNull();
  await userEvent.click(await tile("Combinations"));
  expect(screen.getByText("No combination was weak in this period.")).toBeVisible();
});

it("New user", async () => {
  const unjudged = { ...NONE_WEAK, judged: false };
  answers.set(weakOf("month"), { letters: unjudged, combinations: unjudged, words: unjudged });
  await openView("Weak spots");

  expect(await screen.findByText("Too few samples yet.")).toBeVisible();
  expect(screen.queryByRole("img")).toBeNull();
});

it.each(["Weak spots", "History"] as const)("says that the view %s could not be loaded", async (view) => {
  fetching.mockImplementation(() => Promise.resolve(Response.json({ message: "no" }, { status: 500 })));
  await openView(view);

  expect(await screen.findByText("The statistics could not be loaded.")).toBeVisible();
});

it("says when nothing was typed in a period that weak letters are left from", async () => {
  answers.set(weakOf("month"), { ...WEAK, letters: { ...LETTERS, points: [] } });
  await openView("Weak spots");

  expect(await screen.findByText("Nothing typed in this period.")).toBeVisible();
  expect(rowsOf("Weak letters")).toHaveLength(5);
});

it("keeps the table when the line of a letter cannot be loaded", async () => {
  await openView("Weak spots");

  await press("b");

  expect(await screen.findByText("The statistics could not be loaded.")).toBeVisible();
  expect(rowsOf("Weak letters")).toHaveLength(5);
});

it("drops the weak spots of an older period", async () => {
  let answer: (response: Response) => void = vi.fn();
  answers.set(weakOf("day"), { ...WEAK, letters: { ...LETTERS, weak: 2 } });
  render(<Opened />);
  fetching.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  await choose("Weak spots");
  await choose("Day");
  await tile("Letters");

  await act(async () => {
    answer(Response.json(WEAK));
    await Promise.resolve();
  });

  expect(await tile("Letters")).toHaveTextContent("2weak now");
});

it("lists the tests with the numbers of correction over them", async () => {
  await openView("History");

  expect(await screen.findByText("3 tests")).toBeVisible();
  const numbers = ["Mistakes", "Corrected", "Left wrong", "Erased letters", "Time on corrections"];
  expect(numbers.map((name) => screen.getByRole("group", { name }).textContent)).toEqual([
    "Mistakes1312",
    "Corrected119091 % of them",
    "Left wrong122",
    "Erased letters2046",
    "Time on corrections14 min8 % of the typing",
  ]);
  expect(rowsOf("Tests")).toEqual([
    "Jun 30, 18:101 min49 wpm95 %61",
    "Jun 29, 09:071 min 37 s40 wpm90 %110",
    "Jun 2, 08:0030 s52 wpm98 %22",
  ]);
  await press("Jun 29, 09:07");
  expect(onOpenTest).toHaveBeenCalledExactlyOnceWith("t2");
});

it("Tests with the most mistakes", async () => {
  await openView("History");
  await press("Mistakes");
  expect(rowsOf("Tests")[0]).toContain("Jun 2, 08:00");

  await press("Mistakes");

  expect(rowsOf("Tests")[0]).toContain("Jun 29, 09:07");
  expect(screen.getByRole("columnheader", { name: "Mistakes" })).toHaveAttribute("aria-sort", "descending");
});

it.each([
  ["Test", "Jun 2"],
  ["Length", "Jun 2"],
  ["Speed", "Jun 29"],
  ["Accuracy", "Jun 29"],
  ["Left wrong", "Jun 29"],
])("sorts the tests by %s", async (column, first) => {
  await openView("History");

  await press(column);

  expect(rowsOf("Tests")[0]).toContain(`${first},`);
});

it("More tests than fit", async () => {
  const rows = Array.from({ length: 200 }, (_, at) => row(`t${String(at)}`, "2026-06-30T18:10:00.000+02:00", 1, 0));
  answers.set(testsOf("month"), { ...TESTS, count: 250, rows });
  await openView("History");

  expect(await screen.findByText("The newest 200 of 250.")).toBeVisible();
  expect(screen.getByText("250 tests")).toBeVisible();
  expect(rowsOf("Tests")).toHaveLength(200);
});

it("lists practice alone, and says when there is none", async () => {
  answers.set(testsOf("month", "practice"), { ...TESTS, count: 2 });
  const none = { mistakes: 0, corrected: 0, left: 0, erased: 0, seconds: 0, share: 0 };
  answers.set(testsOf("day", "practice"), { count: 0, corrections: none, rows: [] });
  await openView("History");

  await choose("Practice");

  expect(await screen.findByText("2 exercises")).toBeVisible();
  await choose("Day");
  expect(await screen.findByText("No practice in this period.")).toBeVisible();
  expect(screen.queryByRole("table")).toBeNull();
});
