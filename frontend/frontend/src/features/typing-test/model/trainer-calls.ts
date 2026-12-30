import type {
  ChangePageSettingsRequest,
  FinishTestRequest,
  PageSettingsResponse,
  PracticeRequest,
  RecordKeysRequest,
  ResultsResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";

/** What the trainer does for the page. */
export interface TrainerCalls {
  /** A test of this length; of what the user chose to train, when `practice` tells it. */
  readonly startTest: (seconds: number, practice?: PracticeRequest) => Promise<CallOutcome<StartTimedTestResponse>>;
  /** `closing` when the page may be gone before the answer. */
  readonly recordKeys: (test: string, keys: RecordKeysRequest, closing: boolean) => Promise<CallOutcome<undefined>>;
  readonly finishTest: (test: string, ending: FinishTestRequest) => Promise<CallOutcome<ResultsResponse>>;
  readonly checkTrainer: () => Promise<CallOutcome<undefined>>;
  /** The choices made on the page, also before the last start. */
  readonly loadPageSettings: () => Promise<CallOutcome<PageSettingsResponse>>;
  readonly keepPageSettings: (settings: ChangePageSettingsRequest) => Promise<CallOutcome<undefined>>;
}
