import { afterEach, expect, it, vi } from "vitest";
import { loadMistakes } from "./load-mistakes";

const none = { state: "none", mistakes: [] };

afterEach(() => {
  vi.unstubAllGlobals();
});

it("gets the mistakes", async () => {
  const mistakes = { all: none, letters: none, combinations: none, words: none, numbers: none, symbols: none };
  const fetching = vi.fn(() => Promise.resolve(Response.json(mistakes)));
  vi.stubGlobal("fetch", fetching);

  await expect(loadMistakes()).resolves.toEqual({ kind: "done", value: mistakes });
  expect(fetching).toHaveBeenCalledWith("/api/mistake-practice", expect.objectContaining({ method: "GET" }));
});
