import type { Page } from "@playwright/test";

type Row = readonly [id: string, names: readonly string[], mixes?: readonly string[]];

/** What the pictures show of the lessons that were typed; every other one is new. */
const KNOWN = new Map<string, object>([
  ...["f", "j", "k", "s", "e", "in", "er"].map((name) => [name, { state: "passed" }] as const),
  ["d", { state: "repeat" }],
  ["a", { state: "begun", step: "words" }],
  ["es", { state: "begun", step: "combinations" }],
]);

/** The same for the letters in Colemak. */
const KNOWN_IN_COLEMAK = new Map<string, object>(["t", "n"].map((name) => [name, { state: "passed" }]));

const lesson = (name: string, mix = false, known = KNOWN) => ({
  name,
  mix,
  state: "new",
  ...(!mix && known.get(name)),
});
const part = ([id, names, mixes = [id]]: Row, known = KNOWN) => ({
  id,
  lessons: [...names.map((name) => lesson(name, false, known)), ...mixes.map((name) => lesson(name, true))],
});

const LETTERS: readonly Row[] = [
  ["home-row", Array.from("fjdksalgh")],
  ["top-row", Array.from("rueiwotyqp")],
  ["bottom-row", Array.from("vmcnbxz")],
  ["together", [], ["left-hand", "right-hand", "all"]],
];
const COLEMAK_LETTERS: readonly Row[] = [
  ["home-row", Array.from("tnseraiodh")],
  ["top-row", Array.from("plfuwygjq")],
  ["bottom-row", Array.from("vmckbxz")],
  ["together", [], ["left-hand", "right-hand", "all"]],
];
const COMBINATIONS: readonly Row[] = [
  ["2", "in er es re ed te ti on at en ng st".split(" ")],
  ["3", "ing ion ive ate ent ter ers ess ted con pro est".split(" ")],
  ["4", "tion ting atio able ions with ated ring ence ight cont ally".split(" ")],
  ["5", "ation tions ating ction ement ments ition ology ional ously press ility".split(" ")],
];

const course = (what: string, passed: number, total: number, rows: readonly Row[] = [], known = KNOWN) => ({
  what,
  passed,
  total,
  parts: rows.map((row) => part(row, known)),
});

/** The courses that do not go by rows and that the pictures do not open. */
const CLOSED = [course("words", 0, 3), course("numbers", 0, 13), course("symbols", 0, 36)];

/** The courses; `next` is the lesson of letters they offer. */
const coursesWith = (next: string) => ({
  courses: [
    { ...course("letters", 6, 32, LETTERS), next: lesson(next) },
    { ...course("combinations", 2, 52, COMBINATIONS), next: lesson("es") },
    ...CLOSED,
  ],
});
const COLEMAK_COURSES = {
  courses: [
    {
      ...course("letters", 2, 32, COLEMAK_LETTERS, KNOWN_IN_COLEMAK),
      next: lesson("s", false, KNOWN_IN_COLEMAK),
    },
    course("combinations", 2, 196),
    ...CLOSED,
  ],
};

const LINES = [
  "last small data area camera alarm salad",
  "about around table again animal vary plan",
  "always company national capital data have",
].map((text) => ({ what: "letters", name: "a", step: "words", words: text.split(" ") }));
const START = {
  id: "0".repeat(32),
  seconds: 3600,
  spots: [{ what: "letters", name: "a" }],
  lines: LINES,
  lesson: { capitals: false },
};

const SPEEDS = [38, 41, 36, 40, 44, 42, 45, 43, 46, 44];
const SPEED_EVERY_S = 15;
const RESULTS = {
  speed: 42,
  accuracy: 97,
  consistency: 78,
  speed_by_time: SPEEDS.map((speed, at) => ({ second: (at + 1) * SPEED_EVERY_S, speed })),
  trained: [{ what: "letters", name: "a", first_right: 91_000, last_right: 98_000, step: "mixed", passed: true }],
};

/** Makes the trainer answer with the courses of the layout, the lesson of "a" and its results as the pictures show them. */
export async function answerWithLessons(page: Page): Promise<void> {
  let next = "a";
  await page.route("**/api/lessons", (route) => route.fulfill({ json: START }));
  await page.route("**/api/lessons?*", (route) => {
    const layout = new URL(route.request().url()).searchParams.get("layout");
    return route.fulfill({ json: layout === "colemak" ? COLEMAK_COURSES : coursesWith(next) });
  });
  await page.route("**/api/tests/*/lines", (route) => route.fulfill({ json: { line: LINES[0], last_right: 97_000 } }));
  await page.route("**/api/tests/*/finish", (route) => {
    next = "l";
    return route.fulfill({ json: RESULTS });
  });
}
