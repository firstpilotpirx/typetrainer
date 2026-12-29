import type {
  FinishTestRequest,
  RecordKeysRequest,
  ResultsResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import type { CallOutcome } from "./call-outcome";

/** What the trainer does for the page. */
export interface TrainerCalls {
  readonly startTest: (seconds: number) => Promise<CallOutcome<StartTimedTestResponse>>;
  /** `closing` when the page may be gone before the answer. */
  readonly recordKeys: (test: string, keys: RecordKeysRequest, closing: boolean) => Promise<CallOutcome<undefined>>;
  readonly finishTest: (test: string, ending: FinishTestRequest) => Promise<CallOutcome<ResultsResponse>>;
  readonly checkTrainer: () => Promise<CallOutcome<undefined>>;
}
