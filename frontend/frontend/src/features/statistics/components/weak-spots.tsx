import type { PeriodRequest, WeakKindResponse, WeakProgressResponse } from "../../../shared/api";
import { cutText, thenText, WEAK_KINDS, type WeakKind } from "../model";
import { NotLoaded } from "./not-loaded";
import { PeriodLine } from "./period-line";
import { ProgressSection } from "./progress-section";
import { Tile } from "./tile";
import type { WeakProgress } from "./use-weak-progress";
import { WeakTable } from "./weak-table";

interface KindsProps {
  readonly kinds: WeakProgressResponse;
  readonly chosen: WeakKind;
  readonly onChoose: (kind: WeakKind) => void;
}

/** How many are weak of each kind; the chosen kind is shown below. */
function Kinds({ kinds, chosen, onChoose }: KindsProps) {
  return (
    <div className="grid gap-4 lg:grid-cols-3">
      {WEAK_KINDS.map((kind) => {
        const { weak, learned, new: fresh } = kinds[kind.what];
        return (
          <Tile
            key={kind.what}
            label={kind.label}
            value={weak}
            unit="weak now"
            isChosen={kind === chosen}
            onChoose={() => {
              onChoose(kind);
            }}
          >
            <span className="mt-1 flex gap-4 py-1 font-medium">
              <span className="text-success">{`✓ ${String(learned)} learned`}</span>
              <span className="text-danger">{`+ ${String(fresh)} new`}</span>
            </span>
          </Tile>
        );
      })}
    </div>
  );
}

interface LineProps extends Pick<WeakProgress, "kind" | "setSpot" | "line" | "hasLineFailed"> {
  readonly period: PeriodRequest;
  readonly points: WeakKindResponse["points"];
}

/** The line of the picked one, or how many were weak over the period. */
function Line({ kind, setSpot, line, hasLineFailed, period, points }: LineProps) {
  const name = line?.spot.name;
  const title = line === undefined ? `Weak ${kind.what}` : "Right";
  const shown =
    line === undefined
      ? { label: title, unit: "weak", period, points: points.map((point) => ({ ...point, value: point.weak })) }
      : {
          label: `${title} ${line.spot.name}`,
          unit: "%",
          period: line.period,
          points: line.points.map((point) => ({ ...point, value: point.right })),
        };
  return (
    <ProgressSection
      title={title}
      name={name}
      back={`All weak ${kind.what}`}
      onBack={() => {
        setSpot(undefined);
      }}
    >
      {hasLineFailed && <NotLoaded />}
      {!hasLineFailed && shown.points.length === 0 && (
        <p>{name === undefined ? "Nothing typed in this period." : `Nothing about ${name} in this period.`}</p>
      )}
      {!hasLineFailed && shown.points.length > 0 && <PeriodLine {...shown} />}
    </ProgressSection>
  );
}

/** The weak letters, combinations or words of a period and how they went. */
export function WeakSpots({ counted, hasFailed, kind, setKind, spot, setSpot, ...line }: WeakProgress) {
  if (hasFailed) return <NotLoaded />;
  if (counted === undefined) return null;
  const { period, kinds } = counted;
  const { count, judged, points, rows } = kinds[kind.what];
  const cut = cutText("first", count);
  return (
    <>
      <Kinds kinds={kinds} chosen={kind} onChoose={setKind} />
      {count === 0 ? (
        <p role="status">{judged ? `No ${kind.one} was weak in this period.` : "Too few samples yet."}</p>
      ) : (
        <>
          <Line kind={kind} setSpot={setSpot} {...line} period={period} points={points} />
          <div className="flex flex-col gap-3">
            <WeakTable kind={kind} rows={rows} picked={spot} onPick={setSpot} />
            {cut !== undefined && <p className="text-small text-text-muted">{cut}</p>}
            <p className="text-small text-text-muted">
              {`Then: ${thenText(period)}. Now: the last 3 days you typed it. Tests and practice count together. Click one to see its line.`}
            </p>
          </div>
        </>
      )}
    </>
  );
}
