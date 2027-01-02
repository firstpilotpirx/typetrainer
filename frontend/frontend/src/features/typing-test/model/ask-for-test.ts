import type { StartLessonResponse, StartMistakePracticeResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { InLayout, NewTest, Wish } from "./new-test";
import type { TrainerCalls } from "./trainer-calls";

/** Asks for a text of this length; a lesson has its own. Only letters depend on the layout. */
export async function askForTest(
  calls: Pick<TrainerCalls, "startTest" | "startSteps" | "startLesson">,
  { lesson, steps, layout }: Wish & InLayout,
  seconds: number,
): Promise<CallOutcome<NewTest>> {
  if (lesson !== undefined) return withWords(await calls.startLesson({ ...lesson, layout }));
  return steps === undefined
    ? calls.startTest(seconds)
    : withWords(await calls.startSteps(seconds, { ...steps, layout }));
}

/** Practice by steps or a lesson as a text of its first lines. */
function withWords(outcome: CallOutcome<StartLessonResponse | StartMistakePracticeResponse>): CallOutcome<NewTest> {
  if (outcome.kind !== "done") return outcome;
  const { id, seconds: length, ...start } = outcome.value;
  const words = start.lines.flatMap((line) => line.words);
  return { kind: "done", value: { id, seconds: length, words, steps: start } };
}
