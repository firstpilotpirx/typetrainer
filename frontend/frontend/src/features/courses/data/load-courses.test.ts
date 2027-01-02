import { afterEach, expect, it, vi } from "vitest";
import { COURSES } from "../model/fake-courses";
import { loadCourses } from "./load-courses";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("gets the courses of the layout", async () => {
  const fetching = vi.fn(() => Promise.resolve(Response.json(COURSES)));
  vi.stubGlobal("fetch", fetching);

  await expect(loadCourses("colemak_dh")).resolves.toEqual({ kind: "done", value: COURSES });
  expect(fetching).toHaveBeenCalledWith("/api/lessons?layout=colemak_dh", expect.objectContaining({ method: "GET" }));
});
