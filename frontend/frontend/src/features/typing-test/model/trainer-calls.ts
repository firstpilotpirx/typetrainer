import type {
  AddLineResponse,
  ChangePageSettingsRequest,
  FinishTestRequest,
  RecordKeysRequest,
  ResultsResponse,
  StartLessonResponse,
  StartMistakePracticeResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { ChosenKeyboard } from "../../../shared/keyboard";
import type { InLayout, LessonWish, StepsWish } from "./new-test";

/** The choices made on the page that outlast a start. */
export interface KeptChoices extends ChosenKeyboard {
  readonly enter_at_line_end: boolean;
  readonly keyboard_in_lessons: boolean;
  readonly keyboard_in_tests: boolean;
}

/** What the trainer does for the page. */
export interface TrainerCalls {
  /** A normal test of this length. */
  readonly startTest: (seconds: number) => Promise<CallOutcome<StartTimedTestResponse>>;
  /** Practice of mistakes by steps. */
  readonly startSteps: (
    seconds: number,
    wish: StepsWish & InLayout,
  ) => Promise<CallOutcome<StartMistakePracticeResponse>>;
  readonly startLesson: (wish: LessonWish & InLayout) => Promise<CallOutcome<StartLessonResponse>>;
  /** The line after the `have` lines of the page. */
  readonly addLine: (test: string, have: number) => Promise<CallOutcome<AddLineResponse>>;
  /** `closing` when the page may be gone before the answer. */
  readonly recordKeys: (test: string, keys: RecordKeysRequest, closing: boolean) => Promise<CallOutcome<undefined>>;
  readonly finishTest: (test: string, ending: FinishTestRequest) => Promise<CallOutcome<ResultsResponse>>;
  /** The version of the trainer. */
  readonly checkTrainer: () => Promise<CallOutcome<string>>;
  /** The choices made on the page, also before the last start. */
  readonly loadPageSettings: () => Promise<CallOutcome<KeptChoices>>;
  readonly keepPageSettings: (settings: ChangePageSettingsRequest) => Promise<CallOutcome<undefined>>;
}
