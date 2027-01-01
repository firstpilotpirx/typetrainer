import { LineChart } from "@kit/charts";
import { AppBar, Button, Grid, Heading, Kbd, Row, Stack, Text } from "@kit/ui";
import { speedOfPractice, steps, type Trained, trained } from "./trained-data";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "statistics", label: "Statistics" },
];

function stay() {
  return undefined;
}

function Figure({ value, unit, label }: { readonly value: string; readonly unit: string; readonly label: string }) {
  return (
    <div>
      <Text tone="muted">{label}</Text>
      <div className="font-code text-[56px] leading-none font-semibold tabular-nums">
        {value}
        <span className="ml-2 text-[20px] font-normal text-text-muted">{unit}</span>
      </div>
    </div>
  );
}

function Card({ item }: { readonly item: Trained }) {
  const passed = item.step === steps.length;
  return (
    <div className="rounded-[12px] border border-border bg-surface px-5 py-4">
      <div className="flex items-center justify-between">
        <span className="font-code text-[22px] font-semibold">{item.name}</span>
        <span className={`text-[13px] font-medium ${passed ? "text-success" : "text-text-muted"}`}>
          {passed ? "Passed" : `Stopped at ${steps[item.step - 1] ?? ""}`}
        </span>
      </div>
      <div className="mt-2 font-code text-[18px] tabular-nums">
        <span className="text-text-muted">{`${String(item.from)} % → `}</span>
        {`${String(item.to)} %`}
      </div>
    </div>
  );
}

/** The results of the ladder: what every mistake reached. */
export function Results({ onAgain = stay }: { readonly onAgain?: () => void }) {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="practice" onCurrentChange={stay} />
      <main className="px-8">
        <Stack gap={8} className="mx-auto max-w-5xl py-8">
          <Row className="items-end justify-between">
            <Row gap={8}>
              <Figure label="Speed" value="41" unit="wpm" />
              <Figure label="Accuracy" value="94" unit="%" />
              <Figure label="Consistency" value="76" unit="%" />
            </Row>
            <Row gap={2}>
              <Button variant="secondary" size="lg" onClick={stay}>
                What you typed
              </Button>
              <Button size="lg" onClick={onAgain}>
                Practise again <Kbd>Tab</Kbd>
              </Button>
            </Row>
          </Row>
          <Stack gap={4}>
            <Heading level={2}>Trained mistakes</Heading>
            <Grid columns={3} gap={4}>
              {trained.map((item) => (
                <Card key={item.name} item={item} />
              ))}
            </Grid>
            <Text size="small" tone="muted">From the first line to the last one. A mistake leaves the list when it stays right in the next days.</Text>
          </Stack>
          <LineChart title="Speed during the practice" data={speedOfPractice} series={[{ key: "speed", label: "Speed" }]} unit="wpm" className="h-44 [&_ul]:hidden" />
        </Stack>
      </main>
    </div>
  );
}

export default function Screen() {
  return <Results />;
}
