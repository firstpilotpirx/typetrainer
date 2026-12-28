import type { SpeedPointResponse } from "../../../shared/api";
import { PLOT, type SpeedChart, speedChart } from "../model";

const TICK = 6;
const DOT_RADIUS = 4;
const LABEL_GAP = 8;
/** Moves a label so that its middle, not its base, stands at its place. */
const HALF_LETTER = 4.25;
/** The highest label stays inside the drawing. */
const TOP_LABEL = 4.25;
const LABEL_BASE = 16.5;
/** Half of the last label, which may not leave the drawing. */
const LAST_LABEL_HALF = 12.5;

function SpeedAxis({ speeds }: Pick<SpeedChart, "speeds">) {
  return (
    <>
      {speeds.map(({ speed, y }) => (
        <g key={speed}>
          <path
            className="stroke-border stroke-dashed"
            d={`M${String(PLOT.left)},${String(y)}H${String(PLOT.right)}`}
          />
          <path className="stroke-border" d={`M${String(PLOT.left - TICK)},${String(y)}h${String(TICK)}`} />
          <text
            className="fill-text-muted"
            textAnchor="end"
            x={PLOT.left - LABEL_GAP}
            y={Math.max(y, PLOT.top + TOP_LABEL) + HALF_LETTER}
          >
            {speed}
          </text>
        </g>
      ))}
    </>
  );
}

function TimeAxis({ times }: Pick<SpeedChart, "times">) {
  return (
    <>
      {times.map(({ second, x }) => (
        <g key={second}>
          <path className="stroke-border" d={`M${String(x)},${String(PLOT.bottom)}v${String(TICK)}`} />
          <text
            className="fill-text-muted"
            textAnchor="middle"
            x={Math.min(x, PLOT.width - LAST_LABEL_HALF)}
            y={PLOT.bottom + LABEL_BASE}
          >
            {second} s
          </text>
        </g>
      ))}
    </>
  );
}

interface SpeedOverTimeProps {
  readonly points: readonly SpeedPointResponse[];
}

/** How the speed changed during the test. */
export function SpeedOverTime({ points }: SpeedOverTimeProps) {
  const { dots, curve, speeds, times } = speedChart(points);
  const told = points.map(({ second, speed }) => `${String(second)} s: ${String(Math.round(speed))} wpm`).join(", ");
  return (
    <figure className="flex flex-col gap-2">
      <figcaption className="relative top-px font-semibold">Speed during the test</figcaption>
      <div className="overflow-x-auto">
        <svg
          role="img"
          aria-label={`Speed during the test, ${told}`}
          viewBox={`0 0 ${String(PLOT.width)} ${String(PLOT.height)}`}
          className="w-full min-w-2xl fill-none text-small"
        >
          <SpeedAxis speeds={speeds} />
          <path
            className="stroke-border"
            d={`M${String(PLOT.left)},${String(PLOT.top)}V${String(PLOT.bottom)}H${String(PLOT.right)}`}
          />
          <TimeAxis times={times} />
          <path className="stroke-accent stroke-2" d={curve} />
          {dots.map(({ x, y }) => (
            <circle key={x} className="fill-accent" cx={x} cy={y} r={DOT_RADIUS} />
          ))}
        </svg>
      </div>
    </figure>
  );
}
