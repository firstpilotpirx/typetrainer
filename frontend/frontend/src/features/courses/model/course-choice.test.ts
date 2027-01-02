import { expect, it } from "vitest";
import { afterStart, chooseCourse, FIRST_COURSE, pickSeveral, toggleLesson, withCapitals } from "./course-choice";

it("starts with letters, without capitals and with one lesson a click", () => {
  expect(FIRST_COURSE).toEqual({ what: "letters", capitals: false, picked: undefined });
});

it("a second click takes a picked lesson out again", () => {
  const both = toggleLesson(toggleLesson(pickSeveral(FIRST_COURSE, true), "r"), "b");

  expect(both.picked).toEqual(["r", "b"]);
  expect(toggleLesson(both, "r").picked).toEqual(["b"]);
  expect(pickSeveral(both, false).picked).toBeUndefined();
});

it("another course drops the picked lessons and keeps the capitals", () => {
  const picked = { ...toggleLesson(pickSeveral(FIRST_COURSE, true), "r"), capitals: true };

  expect(chooseCourse(picked, "symbols")).toEqual({ what: "symbols", capitals: true, picked: [] });
  expect(chooseCourse(picked, "words").picked).toBeUndefined();
  expect(chooseCourse(FIRST_COURSE, "symbols").picked).toBeUndefined();
});

it("the course of a started lesson opens next, without picked lessons", () => {
  const picked = toggleLesson(pickSeveral(FIRST_COURSE, true), "r");

  expect(afterStart(picked, "combinations")).toEqual({ what: "combinations", capitals: false, picked: undefined });
});

it("No switch for numbers: they never get capitals", () => {
  const choice = { ...FIRST_COURSE, capitals: true };

  expect(withCapitals(choice, { what: "numbers", mix: "all" })).toMatchObject({ capitals: false });
  expect(withCapitals(choice, { what: "letters", items: ["b"] })).toEqual({
    what: "letters",
    items: ["b"],
    capitals: true,
  });
});
