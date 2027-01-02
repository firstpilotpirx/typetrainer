import type { SpeedPointResponse } from "../../../shared/api";
import { LineChart } from "../../../shared/ui/line-chart";

const SIZE = { height: 148.5, bottom: 114, mostLabels: 12 };

interface SpeedOverTimeProps {
  readonly title: string;
  readonly points: readonly SpeedPointResponse[];
}

/** How the speed changed during the test. */
export function SpeedOverTime({ title, points }: SpeedOverTimeProps) {
  return (
    <figure className="flex flex-col gap-2">
      <figcaption className="font-semibold">{title}</figcaption>
      <LineChart
        label={title}
        unit="wpm"
        {...SIZE}
        points={points.map(({ second, speed }) => ({
          label: `${String(second)} s`,
          value: speed,
        }))}
      />
    </figure>
  );
}
