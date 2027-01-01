import { type LinePoint, type LineSize, PLOT, plotLine } from "./plot-line";

const TICK = 6;
const DOT_RADIUS = 4;
const LABEL_GAP = 8;
/** Moves a label so that its middle, not its base, stands at its place. */
const HALF_LETTER = 4.25;
/** The highest label stays inside the drawing. */
const TOP_LABEL = 4.25;
const LABEL_BASE = 16.5;

type Plotted = ReturnType<typeof plotLine>;

function ValueAxis({ marks }: Pick<Plotted, "marks">) {
  return (
    <>
      {marks.map(({ value, y }) => (
        <g key={value}>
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
            {value}
          </text>
        </g>
      ))}
    </>
  );
}

function PointAxis({ labels, bottom }: Pick<Plotted, "labels"> & Pick<LineSize, "bottom">) {
  return (
    <>
      {labels.map(({ label, x, textX, anchor }) => (
        <g key={x}>
          <path className="stroke-border" d={`M${String(x)},${String(bottom)}v${String(TICK)}`} />
          <text className="fill-text-muted" textAnchor={anchor} x={textX} y={bottom + LABEL_BASE}>
            {label}
          </text>
        </g>
      ))}
    </>
  );
}

interface LineChartProps extends LineSize {
  /** What the line shows. */
  readonly label: string;
  readonly unit: string;
  /** From left to right. */
  readonly points: readonly LinePoint[];
}

/** A smooth line through the points; a screen reader reads their values. */
export function LineChart({ label, unit, points, ...size }: LineChartProps) {
  const { bottom } = size;
  const { dots, curve, marks, labels } = plotLine(points, size);
  const told = points.map((point) => `${point.label}: ${String(Math.round(point.value))} ${unit}`);
  return (
    <div className="overflow-x-auto">
      <svg
        role="img"
        aria-label={[label, ...told].join(", ")}
        viewBox={`0 0 ${String(PLOT.width)} ${String(size.height)}`}
        fill="none"
        className="w-full min-w-2xl text-small"
      >
        <ValueAxis marks={marks} />
        <path
          className="stroke-border"
          d={`M${String(PLOT.left)},${String(PLOT.top)}V${String(bottom)}H${String(PLOT.right)}`}
        />
        <PointAxis labels={labels} bottom={bottom} />
        <path className="stroke-accent" strokeWidth="2" d={curve} />
        {dots.map(({ x, y }) => (
          <circle key={x} className="fill-accent" cx={x} cy={y} r={DOT_RADIUS} />
        ))}
      </svg>
    </div>
  );
}
