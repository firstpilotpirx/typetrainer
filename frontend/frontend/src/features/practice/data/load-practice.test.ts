import { afterEach, expect, it, vi } from "vitest";
import { loadPractice } from "./load-practice";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("gets the groups", async () => {
  const groups = { letters: [], combinations: [], words: [], numbers: [], symbols: [] };
  const fetching = vi.fn(() => Promise.resolve(Response.json(groups)));
  vi.stubGlobal("fetch", fetching);

  await expect(loadPractice()).resolves.toEqual({ kind: "done", value: groups });
  expect(fetching).toHaveBeenCalledWith("/api/practice", expect.objectContaining({ method: "GET" }));
});
