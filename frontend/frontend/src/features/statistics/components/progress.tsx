import { Button } from "../../../shared/ui/button";
import { LineChart } from "../../../shared/ui/line-chart";
import { changeText, type Counted, type Measure, MEASURES, pointLabel } from "../model";

const SIZE = { height: 224, bottom: 189, mostLabels: 15 };

interface ProgressProps {
  readonly counted: Counted;
  readonly measure: Measure;
  readonly onMeasure: (measure: Measure) => void;
  /** Goes back from the picked spot to the whole typing. */
  readonly onShowEverything: () => void;
}

/** The three numbers; the pressed one is drawn below. */
function Figures({ counted, measure, onMeasure }: Omit<ProgressProps, "onShowEverything">) {
  const { question, progress } = counted;
  return (
    <div className="grid gap-4 lg:grid-cols-3">
      {MEASURES.map((one) => {
        const now = progress.now && one.of(progress.now);
        const look = one === measure ? "border-accent" : "border-border hover:bg-surface-hover";
        return (
          <button
            key={one.label}
            type="button"
            aria-pressed={one === measure}
            className={`flex cursor-pointer flex-col items-start rounded-card border bg-surface px-5 py-3 ${look}`}
            onClick={() => {
              onMeasure(one);
            }}
          >
            <span className="py-1 text-text-muted">{one.label}</span>
            <span className="h-11 font-code text-number font-semibold tabular-nums">
              {now === undefined ? "–" : Math.round(now)}
              <span className="ml-2 text-tile font-normal text-text-muted">{one.unit}</span>
            </span>
            <span className="mt-1 py-1 text-small text-text-muted">
              {changeText(question.period, now, progress.before && one.of(progress.before))}
            </span>
          </button>
        );
      })}
    </div>
  );
}

function Line({ counted, measure }: Pick<ProgressProps, "counted" | "measure">) {
  const { question, progress } = counted;
  const points = progress.points.flatMap((point) => {
    const value = measure.of(point);
    return value === undefined ? [] : [{ label: pointLabel(point, question.period), value }];
  });
  return <LineChart label={measure.label} unit={measure.unit} {...SIZE} points={points} />;
}

/** The numbers of the period and how the chosen one changed, of the whole typing or of the picked spot. */
export function Progress({ counted, measure, onMeasure, onShowEverything }: ProgressProps) {
  const name = counted.question.spot?.name;
  const isTyped = counted.progress.now !== undefined;
  return (
    <>
      {isTyped && <Figures counted={counted} measure={measure} onMeasure={onMeasure} />}
      <section className="flex flex-col gap-3">
        <div className="flex h-8 items-center gap-3">
          <h2 className="text-tile font-semibold">
            {measure.label}
            {name !== undefined && <span className="font-code text-accent"> {name}</span>}
          </h2>
          {name !== undefined && (
            <Button look="small" onClick={onShowEverything}>
              Show everything
            </Button>
          )}
        </div>
        {isTyped ? <Line counted={counted} measure={measure} /> : <p>Nothing about {name} in this period.</p>}
      </section>
    </>
  );
}
