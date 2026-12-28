interface FigureProps {
  readonly label: string;
  /** Shown as a whole number. */
  readonly value: number;
  readonly unit: string;
}

/** One large number of the results. */
export function Figure({ label, value, unit }: FigureProps) {
  return (
    <div role="group" aria-label={label}>
      <p className="text-text-muted">{label}</p>
      <p className="relative top-px font-code text-figure font-semibold tabular-nums">
        {Math.round(value)}
        <span className="ml-2 text-unit font-normal text-text-muted">{unit}</span>
      </p>
    </div>
  );
}
