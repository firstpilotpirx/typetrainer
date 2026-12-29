import { useEffect, useState } from "react";
import type { WeakSpotReportResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import { loadWeakSpots } from "../data";

/** Which tests a report covers. */
export type TestScope = "all" | "this";

/** The shown report; both are missing while it is loaded. */
export interface ShownReport {
  readonly scope: TestScope;
  readonly report: WeakSpotReportResponse | undefined;
  readonly hasFailed: boolean;
}

interface LoadedReport {
  readonly scope: TestScope;
  readonly outcome: CallOutcome<WeakSpotReportResponse>;
}

/** The weak spots over all tests, or on a switch those of this test. */
export function useWeakSpots(test: string): ShownReport & { readonly setScope: (scope: TestScope) => void } {
  const [scope, setScope] = useState<TestScope>("all");
  const [loaded, setLoaded] = useState<LoadedReport>();
  useEffect(() => {
    let left = false;
    void loadWeakSpots(scope === "this" ? test : undefined).then((outcome) => {
      if (!left) setLoaded({ scope, outcome });
    });
    return () => {
      left = true;
    };
  }, [test, scope]);
  const outcome = loaded?.scope === scope ? loaded.outcome : undefined;
  const report = outcome?.kind === "done" ? outcome.value : undefined;
  return { scope, setScope, report, hasFailed: outcome !== undefined && report === undefined };
}
