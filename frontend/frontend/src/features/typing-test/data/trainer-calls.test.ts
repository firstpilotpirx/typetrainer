import { afterEach, expect, it, vi } from "vitest";
import { trainerCalls } from "./trainer-calls";

const id = "0".repeat(32);
const KEPT = {
  enter_at_line_end: false,
  keyboard: "standard",
  layout: "qwerty",
  keyboard_in_lessons: false,
  keyboard_in_tests: true,
};

function answerWith(answer: () => Promise<Response>) {
  const fetching = vi.fn(answer);
  vi.stubGlobal("fetch", fetching);
  return fetching;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

it("gets a test", async () => {
  const test = { id, seconds: 60, words: ["their"] };
  const fetching = answerWith(() => Promise.resolve(Response.json(test)));

  await expect(trainerCalls.startTest(60)).resolves.toEqual({ kind: "done", value: test });
  expect(fetching).toHaveBeenCalledWith("/api/timed-tests", expect.objectContaining({ body: '{"seconds":60}' }));
});

it.each([{ items: ["b"] }, { mix: "home-row" }])("gets a lesson of %o", async (trained) => {
  const line = { what: "letters", name: "b", step: "keys", words: ["bbnn"] };
  const spots = [{ what: "letters", name: "b" }];
  const given = { id, seconds: 3600, spots, lines: [line], lesson: { capitals: true } };
  const fetching = answerWith(() => Promise.resolve(Response.json(given)));
  const wish = { what: "letters", ...trained, capitals: true, layout: "dvorak" } as const;

  await expect(trainerCalls.startLesson(wish)).resolves.toEqual({ kind: "done", value: given });
  const body = JSON.stringify(wish);
  expect(fetching).toHaveBeenCalledWith("/api/lessons", expect.objectContaining({ method: "POST", body }));
});

it.each([
  { of: "all", layout: "colemak" },
  { spots: [{ what: "letters", name: "b" }], layout: "colemak" },
] as const)("gets practice by steps of %o", async (wish) => {
  const line = { what: "letters", name: "b", step: "keys", words: ["bbnn"] };
  const practice = { id, seconds: 300, spots: [{ what: "letters", name: "b" }], lines: [line] };
  const fetching = answerWith(() => Promise.resolve(Response.json(practice)));

  await expect(trainerCalls.startSteps(300, wish)).resolves.toEqual({ kind: "done", value: practice });
  const body = JSON.stringify({ seconds: 300, ...wish });
  expect(fetching).toHaveBeenCalledWith("/api/mistake-practice", expect.objectContaining({ method: "POST", body }));
});

it("gets the next line", async () => {
  const answer = { last_right: 97_000, line: { what: "letters", name: "b", step: "words", words: ["best"] } };
  const fetching = answerWith(() => Promise.resolve(Response.json(answer)));

  await expect(trainerCalls.addLine(id, 3)).resolves.toEqual({ kind: "done", value: answer });
  expect(fetching).toHaveBeenCalledWith(`/api/tests/${id}/lines`, expect.objectContaining({ body: '{"have":3}' }));
});

it("sends keys, also while the page closes", async () => {
  const fetching = answerWith(() => Promise.resolve(new Response(null, { status: 204 })));

  await expect(trainerCalls.recordKeys(id, { keys: [] }, true)).resolves.toMatchObject({ kind: "done" });
  expect(fetching).toHaveBeenCalledWith(`/api/tests/${id}/keys`, expect.objectContaining({ keepalive: true }));
});

it("finishes a test", async () => {
  const results = { speed: 1, accuracy: 2, consistency: 3, speed_by_time: [] };
  answerWith(() => Promise.resolve(Response.json(results)));

  const outcome = await trainerCalls.finishTest(id, { ended: "time", elapsed_ms: 60_000 });

  expect(outcome).toEqual({ kind: "done", value: results });
});

it("loads the choices made on the page", async () => {
  const kept = { ...KEPT, enter_at_line_end: true };
  const fetching = answerWith(() => Promise.resolve(Response.json(kept)));

  await expect(trainerCalls.loadPageSettings()).resolves.toEqual({ kind: "done", value: kept });
  expect(fetching).toHaveBeenCalledWith("/api/page-settings", expect.objectContaining({ method: "GET" }));
});

it.each([
  [{ letter_layout: "dvorak" }, { layout: "dvorak" }],
  [{ keyboard_shape: "totem" }, { keyboard: "totem" }],
])("loads what only the newer field names: %o", async (newer, chosen) => {
  answerWith(() => Promise.resolve(Response.json({ ...KEPT, ...newer })));

  const outcome = await trainerCalls.loadPageSettings();

  expect(outcome).toEqual({ kind: "done", value: { ...KEPT, ...chosen } });
});

it("keeps the choices made on the page", async () => {
  const fetching = answerWith(() => Promise.resolve(new Response(null, { status: 204 })));

  await expect(trainerCalls.keepPageSettings({ enter_at_line_end: true })).resolves.toMatchObject({ kind: "done" });
  const request = { method: "PUT", body: '{"enter_at_line_end":true}' };
  expect(fetching).toHaveBeenCalledWith("/api/page-settings", expect.objectContaining(request));
});

it("tells a silent trainer", async () => {
  answerWith(() => Promise.reject(new TypeError("failed")));

  await expect(trainerCalls.checkTrainer()).resolves.toEqual({ kind: "silent" });
  await expect(trainerCalls.recordKeys(id, { keys: [] }, false)).resolves.toEqual({ kind: "silent" });
});

it("finds the version of the running trainer", async () => {
  const fetching = answerWith(() => Promise.resolve(Response.json({ version: "0.1.0" })));

  await expect(trainerCalls.checkTrainer()).resolves.toEqual({ kind: "done", value: "0.1.0" });
  expect(fetching).toHaveBeenCalledWith("/api/version", expect.objectContaining({ method: "GET" }));
});

it.each([
  { status: 400, again: false },
  { status: 500, again: true },
])("a refusal with $status may change: $again", async ({ status, again }) => {
  answerWith(() => Promise.resolve(Response.json({ message: "no" }, { status })));

  await expect(trainerCalls.checkTrainer()).resolves.toEqual({ kind: "refused", message: "no", again });
});

it("an answer it does not understand is a refusal", async () => {
  answerWith(() => Promise.resolve(Response.json({ hello: 1 })));

  await expect(trainerCalls.checkTrainer()).resolves.toMatchObject({ kind: "refused", again: false });
});
