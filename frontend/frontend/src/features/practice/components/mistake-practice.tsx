import type { SpotListResponse } from "../../../shared/api";
import { MistakeList } from "./mistake-list";
import { StartPractice } from "./start-practice";

interface MistakePracticeProps {
  /** The mistakes in the chosen group; nothing until they are known. */
  readonly mistakes: SpotListResponse | undefined;
  readonly onStart: () => void;
}

/** Practice of the worst mistakes of a group, which the trainer picks. */
export function MistakePractice({ mistakes, onStart }: MistakePracticeProps) {
  const canStart = mistakes?.state === "found";
  return (
    <>
      {mistakes !== undefined && <MistakeList mistakes={mistakes} />}
      <StartPractice
        look="main"
        canStart={canStart}
        hint={canStart ? "Practises these mistakes, the worst first" : ""}
        onStart={onStart}
      />
    </>
  );
}
