import type { CallOutcome } from "../../../shared/call-outcome";
import type { NewTest, Wish } from "./new-test";
import type { TrainerCalls } from "./trainer-calls";

/** Asks for a text of this length. */
export async function askForTest(
  calls: Pick<TrainerCalls, "startTest" | "startSteps">,
  { practice, steps }: Wish,
  seconds: number,
): Promise<CallOutcome<NewTest>> {
  if (steps === undefined) return calls.startTest(seconds, practice);
  const outcome = await calls.startSteps(seconds, steps);
  if (outcome.kind !== "done") return outcome;
  const { id, seconds: length, spots, lines } = outcome.value;
  const words = lines.flatMap((line) => line.words);
  return { kind: "done", value: { id, seconds: length, words, steps: { spots, lines } } };
}
