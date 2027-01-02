import { CoursesScreen } from "../features/courses";
import { RepeatScreen } from "../features/repeat";
import { StatisticsScreen } from "../features/statistics";
import { Reviewable } from "./reviewable";
import type { Page } from "./use-page";

/** The place the user opened in the menu, while nothing is typed. */
export function OpenedPlace({ place, view, session, learning, repeat, statistics, ...page }: Page) {
  const { keyboard, reviewed, onReview } = page;
  if (!view.resting) return null;
  if (place === "statistics") {
    return (
      <Reviewable reviewed={reviewed} onReview={onReview} back="All tests">
        <StatisticsScreen {...statistics} keyboard={keyboard} onOpenTest={onReview} />
      </Reviewable>
    );
  }
  if (place === "courses") {
    const { choice, courses, setChoice, onLearn } = learning;
    return (
      <CoursesScreen choice={choice} courses={courses} keyboard={keyboard} onChange={setChoice} onStart={onLearn} />
    );
  }
  return (
    <RepeatScreen
      of={repeat.of}
      mistakes={repeat.value}
      onChange={repeat.setOf}
      onStart={() => {
        session.practise({ of: repeat.of });
      }}
    />
  );
}
