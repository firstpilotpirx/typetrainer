import { afterEach, expect, it, vi } from "vitest";
import { loadMistakes, loadPractice } from "./load-practice";

const none = { state: "none", mistakes: [] };

afterEach(() => {
  vi.unstubAllGlobals();
});

it.each([
  ["groups", loadPractice, "/api/practice", {}, []],
  ["mistakes", loadMistakes, "/api/mistake-practice", { all: none }, none],
])("gets the %s", async (_, load, path, more, each) => {
  const groups = { ...more, letters: each, combinations: each, words: each, numbers: each, symbols: each };
  const fetching = vi.fn(() => Promise.resolve(Response.json(groups)));
  vi.stubGlobal("fetch", fetching);

  await expect(load()).resolves.toEqual({ kind: "done", value: groups });
  expect(fetching).toHaveBeenCalledWith(path, expect.objectContaining({ method: "GET" }));
});
