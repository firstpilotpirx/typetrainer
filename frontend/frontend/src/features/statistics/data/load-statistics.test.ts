import { afterEach, expect, it, vi } from "vitest";
import { loadStatistics } from "./load-statistics";

const NO_ROWS = { count: 0, rows: [] };
const STATISTICS = { tests: 1, points: [], letters: NO_ROWS, combinations: NO_ROWS, words: NO_ROWS };
const PROGRESS = { now: { accuracy: 50 }, points: [] };

const question = { period: "week", of: "practice", spot: undefined } as const;
const spot = { what: "words", name: "é&a" } as const;

/** A trainer that gives the statistics, and to the question about a spot this answer. */
function answerWith(aboutSpot: () => Response) {
  const fetching = vi.fn((url: string) =>
    Promise.resolve(url.includes("/spot") ? aboutSpot() : Response.json(STATISTICS)),
  );
  vi.stubGlobal("fetch", fetching);
  return fetching;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

it("asks for the whole typing alone without a spot", async () => {
  const fetching = answerWith(() => Response.json(PROGRESS));

  await expect(loadStatistics(question)).resolves.toEqual({
    kind: "done",
    value: { question, statistics: STATISTICS, progress: STATISTICS },
  });
  expect(fetching.mock.calls.map(([url]) => url)).toEqual(["/api/statistics?period=week&of=practice"]);
});

it("asks for a spot by its name", async () => {
  const fetching = answerWith(() => Response.json(PROGRESS));

  await expect(loadStatistics({ ...question, spot })).resolves.toEqual({
    kind: "done",
    value: { question: { ...question, spot }, statistics: STATISTICS, progress: PROGRESS },
  });
  expect(fetching.mock.calls.at(-1)?.[0]).toBe(
    "/api/statistics/spot?period=week&of=practice&what=words&name=%C3%A9%26a",
  );
});

it("fails when the trainer refuses one of the two", async () => {
  answerWith(() => Response.json({ message: "no" }, { status: 500 }));

  await expect(loadStatistics({ ...question, spot })).resolves.toMatchObject({ kind: "refused" });
});
