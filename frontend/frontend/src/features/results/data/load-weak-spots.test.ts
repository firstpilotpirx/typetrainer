import { afterEach, expect, it, vi } from "vitest";
import { loadWeakSpots } from "./load-weak-spots";

afterEach(() => {
  vi.unstubAllGlobals();
});

it.each([
  [undefined, "/api/weak-spots"],
  ["t1", "/api/tests/t1/weak-spots"],
])("gets the report of the test %s from %s", async (test, path) => {
  const list = { state: "none", spots: [] };
  const report = { letters: list, combinations: list, words: list, symbols: list, mixed_up: [], keyboard_letters: [] };
  const fetching = vi.fn(() => Promise.resolve(Response.json(report)));
  vi.stubGlobal("fetch", fetching);

  await expect(loadWeakSpots(test)).resolves.toEqual({ kind: "done", value: report });
  expect(fetching).toHaveBeenCalledWith(path, expect.objectContaining({ method: "GET" }));
});
