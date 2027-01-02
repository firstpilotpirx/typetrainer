import { afterEach, expect, it, vi } from "vitest";
import { COURSES } from "../model/fake-courses";
import { loadCourses } from "./load-courses";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("gets the courses", async () => {
  const fetching = vi.fn(() => Promise.resolve(Response.json(COURSES)));
  vi.stubGlobal("fetch", fetching);

  await expect(loadCourses()).resolves.toEqual({ kind: "done", value: COURSES });
  expect(fetching).toHaveBeenCalledWith("/api/lessons", expect.objectContaining({ method: "GET" }));
});
