import { changeText, type Counted, type Measure, MEASURES } from "../model";
import { PeriodLine } from "./period-line";
import { ProgressSection } from "./progress-section";
import { Tile } from "./tile";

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
        return (
          <Tile
            key={one.label}
            label={one.label}
            value={now === undefined ? "–" : Math.round(now)}
            unit={one.unit}
            isChosen={one === measure}
            onChoose={() => {
              onMeasure(one);
            }}
          >
            <span className="mt-1 py-1 text-small text-text-muted">
              {changeText(question.period, now, progress.before && one.of(progress.before))}
            </span>
          </Tile>
        );
      })}
    </div>
  );
}

function Line({ counted, measure }: Pick<ProgressProps, "counted" | "measure">) {
  const { question, progress } = counted;
  const points = progress.points.flatMap((point) => {
    const value = measure.of(point);
    return value === undefined ? [] : [{ ...point, value }];
  });
  return <PeriodLine label={measure.label} unit={measure.unit} period={question.period} points={points} />;
}

/** The numbers of the period and how the chosen one changed, of the whole typing or of the picked spot. */
export function Progress({ counted, measure, onMeasure, onShowEverything }: ProgressProps) {
  const name = counted.question.spot?.name;
  const isTyped = counted.progress.now !== undefined;
  return (
    <>
      {isTyped && <Figures counted={counted} measure={measure} onMeasure={onMeasure} />}
      <ProgressSection title={measure.label} name={name} back="Show everything" onBack={onShowEverything}>
        {isTyped ? <Line counted={counted} measure={measure} /> : <p>Nothing about {name} in this period.</p>}
      </ProgressSection>
    </>
  );
}
