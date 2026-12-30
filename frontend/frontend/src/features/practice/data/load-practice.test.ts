import { afterEach, expect, it, vi } from "vitest";
import { loadMistakes, loadPractice } from "./load-practice";

afterEach(() => {
  vi.unstubAllGlobals();
});

it.each([
  ["groups", loadPractice, "/api/practice"],
  ["mistakes", loadMistakes, "/api/practice/mistakes"],
])("gets the %s", async (_, load, path) => {
  const groups = { letters: [], combinations: [], words: [], numbers: [], symbols: [] };
  const fetching = vi.fn(() => Promise.resolve(Response.json(groups)));
  vi.stubGlobal("fetch", fetching);

  await expect(load()).resolves.toEqual({ kind: "done", value: groups });
  expect(fetching).toHaveBeenCalledWith(path, expect.objectContaining({ method: "GET" }));
});
