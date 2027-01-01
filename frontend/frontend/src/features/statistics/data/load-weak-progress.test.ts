import { afterEach, expect, it, vi } from "vitest";
import { loadWeakLine } from "./load-weak-progress";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("asks for a weak spot by its name", async () => {
  const fetching = vi.fn<(url: string) => Promise<Response>>().mockResolvedValue(Response.json({ points: [] }));
  vi.stubGlobal("fetch", fetching);
  const spot = { what: "words", name: "é&a" } as const;

  await expect(loadWeakLine("week", spot)).resolves.toEqual({
    kind: "done",
    value: { period: "week", spot, points: [] },
  });
  expect(fetching.mock.calls).toEqual([
    ["/api/statistics/weak/spot?period=week&what=words&name=%C3%A9%26a", expect.anything()],
  ]);
});
