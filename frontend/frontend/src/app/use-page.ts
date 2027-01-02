import { useState } from "react";
import { afterStart, type LessonChoice, useCourses, withCapitals } from "../features/courses";
import { useRepeat } from "../features/repeat";
import { useStatistics } from "../features/statistics";
import { useTyping } from "../features/typing-test";
import { systemClock } from "../shared/clock";
import type { KeyboardChoice } from "../shared/keyboard";
import type { Reviewed } from "./reviewable";

/** The places of the menu. */
export const PLACES = [
  { id: "test", label: "Test" },
  { id: "courses", label: "Courses" },
  { id: "repeat", label: "Repeat" },
  { id: "statistics", label: "Statistics" },
] as const;

type Place = (typeof PLACES)[number]["id"];
export type Typing = ReturnType<typeof useTyping>;

/** The courses, and the ways into a lesson and back. */
export interface Learning extends ReturnType<typeof useCourses> {
  readonly onLearn: (lesson: LessonChoice) => void;
  readonly onCourses: () => void;
}

/** Everything the screens of the page show and do. */
export interface Page extends Typing, Reviewed {
  /** The open place of the menu. */
  readonly place: Place;
  readonly onOpen: (place: Place) => void;
  readonly keyboard: KeyboardChoice;
  readonly learning: Learning;
  readonly repeat: ReturnType<typeof useRepeat>;
  readonly statistics: ReturnType<typeof useStatistics>;
}

/** The open place of the menu: what is typed tells it; without a test it is the one the user opened. */
function placeOf({ resting, lesson, steps }: Typing["view"], opened: Place): Place {
  if (resting) return opened;
  if (lesson !== undefined) return "courses";
  return steps === undefined ? "test" : "repeat";
}

function keyboardOf({ view: { keyboard, layout }, session }: Typing): KeyboardChoice {
  return {
    keyboard,
    layout,
    onChoose: (change) => {
      session.chooseKeyboard(change);
    },
  };
}

/** What is typed, the place of the menu it belongs to, and what every place needs. */
export function usePage(): Page {
  const typing = useTyping(systemClock);
  const { view, session } = typing;
  const { results, resting } = view;
  const [opened, setOpened] = useState<Place>("test");
  const [reviewed, onReview] = useState<string>();
  const place = placeOf(view, opened);
  const courses = useCourses(place === "courses" && (resting || results !== undefined));
  const repeat = useRepeat(resting && place === "repeat");
  const statistics = useStatistics(place === "statistics");
  const onOpen = (next: Place) => {
    setOpened(next);
    onReview(undefined);
    if (next !== "test") session.rest();
    else if (place !== "test" || results !== undefined) session.start();
  };
  const learning: Learning = {
    ...courses,
    onLearn: (wished) => {
      courses.setChoice(afterStart(courses.choice, wished.what));
      session.learn(withCapitals(courses.choice, wished));
    },
    onCourses: () => {
      onOpen("courses");
    },
  };
  return { ...typing, place, onOpen, keyboard: keyboardOf(typing), learning, repeat, statistics, reviewed, onReview };
}
