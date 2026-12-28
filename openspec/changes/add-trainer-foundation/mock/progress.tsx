import { LineChart, Sparkline } from "@kit/charts";
import { Grid, Heading, Row, SegmentedControl, Stack, Text } from "@kit/ui";
import { useState } from "react";
import { letterProgress, progress } from "./data";

type Period = keyof typeof progress;

/** Progress over time, from normal tests only. */
export function Progress() {
  const [period, setPeriod] = useState<Period>("Week");
  const rows = progress[period].map(([name, speed, accuracy]) => ({ name, speed, accuracy }));

  return (
    <Stack gap={8} className="mx-auto max-w-5xl py-8">
      <Row className="justify-between">
        <div>
          <Heading level={1}>Progress</Heading>
          <Text tone="muted">Normal tests only. Practice is counted apart.</Text>
        </div>
        <SegmentedControl
          aria-label="Period"
          options={[
            { value: "Day", label: "Days" },
            { value: "Week", label: "Weeks" },
            { value: "Month", label: "Months" },
          ]}
          value={period}
          onValueChange={(value) => {
            if (value in progress) setPeriod(value as Period);
          }}
        />
      </Row>
      <Grid columns={2} gap={6}>
        <LineChart title="Speed" data={rows} series={[{ key: "speed", label: "Speed" }]} unit="wpm" className="h-60 [&_ul]:hidden" />
        <LineChart
          title="Accuracy"
          data={rows}
          series={[{ key: "accuracy", label: "Accuracy" }]}
          unit="%"
          className="h-60 [&_ul]:hidden"
        />
      </Grid>
      <Stack gap={3}>
        <Heading level={2}>Weak spots over time</Heading>
        <div className="divide-y divide-border rounded-[12px] border border-border bg-surface">
          {letterProgress.map(({ name, before, now, trend }) => (
            <div key={name} className="flex items-center gap-8 px-6 py-3">
              <span className="w-16 font-code text-[24px] font-semibold">{name}</span>
              <Sparkline values={trend.map((value) => value - Math.min(...trend) + 1)} label={`Accuracy of ${name}`} className="h-8 w-64" />
              <span className="ml-auto font-code tabular-nums text-text-muted">{`${String(before)} %`}</span>
              <span className="text-text-muted">→</span>
              <span className={`w-14 font-code font-semibold tabular-nums ${now >= before ? "text-success-strong" : "text-danger"}`}>
                {`${String(now)} %`}
              </span>
            </div>
          ))}
        </div>
      </Stack>
    </Stack>
  );
}
