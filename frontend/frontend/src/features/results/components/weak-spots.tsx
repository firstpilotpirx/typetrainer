import type { WeakSpotReportResponse } from "../../../shared/api";
import { ChoiceGroup, ChoiceOption } from "../../../shared/ui/choice-group";
import { MixedUp } from "./mixed-up";
import { type OnPractise, SpotCard } from "./spot-card";
import type { ShownReport, TestScope } from "./use-weak-spots";

const SCOPES = [
  ["all", "All tests"],
  ["this", "This test"],
] as const;

interface SpotCardsProps {
  readonly report: WeakSpotReportResponse;
  readonly scope: TestScope;
  readonly onPractise: OnPractise;
}

function SpotCards({ report, scope, onPractise }: SpotCardsProps) {
  const cards = [
    ["Letters", report.letters],
    ["Combinations", report.combinations],
    ["Words", report.words],
    ["Numbers and symbols", report.symbols],
  ] as const;
  return (
    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      {cards.map(([title, list]) => (
        <SpotCard key={title} title={title} list={list} scope={scope} onPractise={onPractise} />
      ))}
    </div>
  );
}

interface WeakSpotsProps extends ShownReport {
  readonly onScopeChange: (scope: TestScope) => void;
  readonly onPractise: OnPractise;
}

/** The report under the results: what the user mistypes or types slowly. */
export function WeakSpots({ scope, report, hasFailed, onScopeChange, onPractise }: WeakSpotsProps) {
  return (
    <>
      <section aria-label="Weak spots" className="flex flex-col gap-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-tile font-semibold">Weak spots</h2>
          <ChoiceGroup label="Which tests">
            {SCOPES.map(([id, label]) => (
              <ChoiceOption
                key={id}
                group="Which tests"
                look="tall"
                label={label}
                checked={id === scope}
                onChange={() => {
                  onScopeChange(id);
                }}
              />
            ))}
          </ChoiceGroup>
        </div>
        {hasFailed && <p role="status">The weak spots could not be loaded.</p>}
        {report !== undefined && <SpotCards report={report} scope={scope} onPractise={onPractise} />}
      </section>
      {report !== undefined && report.mixed_up.length > 0 && <MixedUp pairs={report.mixed_up} />}
    </>
  );
}
