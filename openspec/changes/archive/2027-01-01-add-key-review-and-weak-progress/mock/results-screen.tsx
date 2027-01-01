import { LineChart } from "@kit/charts";
import { AppBar, Button, Grid, Heading, Kbd, Row, SegmentedControl, Stack, Text } from "@kit/ui";
import { confusions, type Spot, speedOfTest, weak } from "./results-data";
import { letters } from "./statistics-data";
import { Keyboard } from "./keyboard";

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

const worst = 70;
/** The letters of the cards keep their numbers. */
const own: Readonly<Record<string, { readonly accuracy: number; readonly speed: number }>> = { r: { accuracy: 86, speed: 35 }, b: { accuracy: 88, speed: 31 } };
const lettersOfReport = letters.map((spot) => ({ ...spot, ...own[spot.name] }));

function SpotRow({ spot, onPick }: { readonly spot: Spot; readonly onPick: () => void }) {
  return (
    <button
      type="button"
      onClick={onPick}
      className="w-full cursor-pointer rounded-[8px] px-3 py-2 text-left hover:bg-surface-hover"
      aria-label={`Practise ${spot.name}`}
    >
      <div className="flex items-baseline justify-between">
        <span className="font-code text-[22px] font-semibold">{spot.name}</span>
        <Text size="small" tone="muted">{`${String(spot.right)} % · ${String(spot.delay)} ms`}</Text>
      </div>
      <div className="mt-1.5 h-1 rounded-full bg-border">
        <div
          className="h-1 rounded-full bg-danger"
          style={{ width: `${String(((100 - spot.right) / (100 - worst)) * 100)}%` }}
        />
      </div>
    </button>
  );
}

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "statistics", label: "Statistics" },
];

function stay() {
  return undefined;
}

/** The report after a test: the result, then what to practise. */
export function Results({ hasWeakSpots }: { readonly hasWeakSpots: boolean }) {
  const onPractice = stay;
  const onTest = stay;
  return (
    <div className="bg-background text-text">
    <AppBar brand="typetrainer" places={places} current="test" onCurrentChange={stay} />
    <main className="px-8">
    <Stack gap={8} className="mx-auto max-w-5xl py-8">
      <Row className="items-end justify-between">
        <Row gap={8}>
          <Figure label="Speed" value="42" unit="wpm" />
          <Figure label="Accuracy" value="94" unit="%" />
          <Figure label="Consistency" value="71" unit="%" />
        </Row>
        <Row gap={2}>
          <Button variant="secondary" size="lg" onClick={onTest}>
            New test <Kbd>Tab</Kbd>
          </Button>
          <Button variant="secondary" size="lg" onClick={stay}>
            What you typed
          </Button>
          {hasWeakSpots && (
            <Button size="lg" onClick={onPractice}>
              Practise weak spots
            </Button>
          )}
        </Row>
      </Row>
      <LineChart
        title="Speed during the test"
        data={speedOfTest}
        series={[{ key: "speed", label: "Speed" }]}
        unit="wpm"
        className="h-44 [&_ul]:hidden"
      />
      {hasWeakSpots && <><Stack gap={4}>
        <Row className="justify-between">
          <Heading level={2}>Weak spots</Heading>
          <SegmentedControl
            aria-label="Which tests"
            options={[
              { value: "all", label: "All tests" },
              { value: "this", label: "This test" },
            ]}
          />
        </Row>
        <Grid columns={4} gap={4}>
          {Object.entries(weak).map(([title, spots]) => (
            <div key={title} className="rounded-[12px] border border-border bg-surface p-3">
              <Text tone="muted" className="px-3">
                {title}
              </Text>
              <div className="mt-2">
                {spots.map((spot) => (
                  <SpotRow key={spot.name} spot={spot} onPick={onPractice} />
                ))}
              </div>
            </div>
          ))}
        </Grid>
      </Stack>
      <Keyboard spots={lettersOfReport} hint="Click a letter to practise it." onPick={stay} />
      <Stack gap={3}>
        <Heading level={2}>Mixed up</Heading>
        <Row gap={3}>
          {confusions.map(({ expected, typed, times }) => (
            <div key={expected} className="flex items-baseline gap-4 rounded-[12px] border border-border bg-surface px-5 py-3">
              <span className="font-code text-[24px]">
                <span className="font-semibold">{expected}</span>
                <span className="text-text-muted"> → </span>
                <span className="font-semibold text-danger">{typed}</span>
              </span>
              <Text size="small" tone="muted" >{`${String(times)} times`}</Text>
            </div>
          ))}
        </Row>
      </Stack></>}
    </Stack>
    </main>
    </div>
  );
}
