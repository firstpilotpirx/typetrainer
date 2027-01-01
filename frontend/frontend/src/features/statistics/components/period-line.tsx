import type { PeriodRequest, ProgressPointResponse } from "../../../shared/api";
import { LineChart } from "../../../shared/ui/line-chart";
import { pointLabel } from "../model";

const SIZE = { height: 224, bottom: 189, mostLabels: 15 };

interface PeriodLineProps {
  readonly label: string;
  readonly unit: string;
  readonly period: PeriodRequest;
  readonly points: readonly (Pick<ProgressPointResponse, "from" | "slot"> & { readonly value: number })[];
}

/** How a number changed over a period. */
export function PeriodLine({ period, points, ...shown }: PeriodLineProps) {
  return (
    <LineChart
      {...shown}
      {...SIZE}
      points={points.map((point) => ({ label: pointLabel(point, period), value: point.value }))}
    />
  );
}
