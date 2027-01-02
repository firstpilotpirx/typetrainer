import { LineChart } from "@kit/charts";
import { AppBar, Button, Grid, Heading, Row, SegmentedControl, Stack, Table, type TableColumn, Text } from "@kit/ui";
import { useState } from "react";
import { combinations, letters, type Measure, type Period, periods, progress, type Spot, totals, words } from "./statistics-data";
import { Keyboard } from "./keyboard";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "statistics", label: "Statistics" },
];
const periodChoices = [
  { value: "day", label: "Day" },
  { value: "week", label: "Week" },
  { value: "month", label: "Month" },
  { value: "year", label: "Year" },
  { value: "all", label: "All time" },
];
const views = [
  { value: "typing", label: "Typing" },
  { value: "weak", label: "Weak spots" },
  { value: "tests", label: "History" },
];
const kindChoices = [
  { value: "tests", label: "Tests" },
  { value: "practice", label: "Practice" },
];
const lengthChoices = ["All", "2", "3", "4", "5"].map((label) => ({ value: label, label }));
const measures: readonly { readonly id: Measure; readonly label: string; readonly unit: string; readonly spread: number }[] = [
  { id: "speed", label: "Speed", unit: "wpm", spread: 9 },
  { id: "accuracy", label: "Accuracy", unit: "%", spread: 4 },
  { id: "consistency", label: "Consistency", unit: "%", spread: 8 },
];
const FIRST_ROWS = 8;
const WEAK = 90;

function stay() {
  return undefined;
}

function changeText(change: number, before: string) {
  if (before === "") return "since the first test";
  return `${change > 0 ? "+" : ""}${String(change)} since ${before}`;
}

interface FigureProps {
  readonly label: string;
  readonly unit: string;
  readonly value: number;
  readonly note: string;
  readonly picked: boolean;
  readonly onPick: () => void;
}

function Figure({ label, unit, value, note, picked, onPick }: FigureProps) {
  return (
    <button
      type="button"
      aria-pressed={picked}
      onClick={onPick}
      className={`cursor-pointer rounded-[12px] border bg-surface px-5 py-4 text-left ${picked ? "border-accent" : "border-border hover:bg-surface-hover"}`}
    >
      <Text tone="muted">{label}</Text>
      <div className="mt-1 font-code text-[44px] leading-none font-semibold tabular-nums">
        {value}
        <span className="ml-2 text-[18px] font-normal text-text-muted">{unit}</span>
      </div>
      <Text size="small" tone="muted" className="mt-2">
        {note}
      </Text>
    </button>
  );
}

interface SpotTableProps {
  readonly title: string;
  readonly name: string;
  readonly spots: readonly Spot[];
  readonly picked: string | undefined;
  readonly onPick: (spot: Spot) => void;
  readonly children?: React.ReactNode;
}

function SpotTable({ title, name, spots, picked, onPick, children }: SpotTableProps) {
  const [all, setAll] = useState(false);
  const columns: TableColumn<Spot>[] = [
    {
      accessorKey: "name",
      header: name,
      cell: ({ row }) => (
        <button
          type="button"
          onClick={() => { onPick(row.original); }}
          className={`cursor-pointer font-code text-[18px] font-semibold hover:text-accent ${picked === row.original.name ? "text-accent" : ""}`}
        >
          {row.original.name}
        </button>
      ),
    },
    {
      accessorKey: "accuracy",
      header: "Accuracy",
      cell: ({ row }) => (
        <span className={`tabular-nums ${row.original.accuracy < WEAK ? "text-danger" : ""}`}>{`${String(row.original.accuracy)} %`}</span>
      ),
    },
    {
      accessorKey: "speed",
      header: "Speed",
      cell: ({ row }) => <span className="tabular-nums">{`${String(row.original.speed)} wpm`}</span>,
    },
  ];
  return (
    <Stack gap={3}>
      <div className="flex h-9 items-center justify-between">
        <Heading level={2}>{title}</Heading>
        {children}
      </div>
      <Table columns={columns} rows={all ? spots : spots.slice(0, FIRST_ROWS)} aria-label={title} />
      {spots.length > FIRST_ROWS && (
        <Button variant="ghost" size="sm" onClick={() => { setAll(!all); }} className="self-start">
          {all ? "Show fewer" : `Show all ${String(spots.length)}`}
        </Button>
      )}
    </Stack>
  );
}

interface TypingProps {
  readonly firstMeasure?: Measure;
  readonly firstSpot?: Spot | undefined;
}

/** The view of the typing: the page as it was under the new row of views. */
export function Typing({ firstMeasure = "speed", firstSpot }: TypingProps) {
  const [period, setPeriod] = useState<Period>("month");
  const [kind, setKind] = useState("tests");
  const [measure, setMeasure] = useState<Measure>(firstMeasure);
  const [spot, setSpot] = useState<Spot | undefined>(firstSpot);
  const [length, setLength] = useState("All");
  const { names, before, tests, practice } = periods[period];
  const harder = kind === "practice" ? 4 : 0;
  const valueOf = (id: Measure) => (spot !== undefined && id !== "consistency" ? spot[id] : totals[period][id]) - harder;
  const shown = measures.find(({ id }) => id === measure) ?? measures[0];
  const ofLength = combinations.filter(({ name }) => length === "All" || name.length === Number(length));
  const count = kind === "tests" ? `${String(tests)} tests` : `${String(practice)} exercises`;
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="statistics" onCurrentChange={stay} />
      <main className="px-8">
        <Stack gap={8} className="mx-auto max-w-5xl py-8">
          <SegmentedControl aria-label="View" options={views} value="typing" onValueChange={stay} className="self-start" />
          <Row className="justify-between">
            <SegmentedControl aria-label="Period" options={periodChoices} value={period} onValueChange={(value) => { setPeriod(value as Period); }} />
            <Row gap={4}>
              <Text tone="muted">{count}</Text>
              <SegmentedControl aria-label="What is counted" options={kindChoices} value={kind} onValueChange={setKind} />
            </Row>
          </Row>
          <Grid columns={3} gap={4}>
            {measures.map(({ id, label, unit }) => (
              <Figure
                key={id}
                label={label}
                unit={unit}
                value={valueOf(id)}
                note={changeText(totals[period].change[id], before)}
                picked={measure === id}
                onPick={() => { setMeasure(id); }}
              />
            ))}
          </Grid>
          <Stack gap={3}>
            <div className="flex h-8 items-center gap-3">
              <Heading level={2}>
                {shown?.label}
                {spot !== undefined && <span className="font-code text-accent">{` ${spot.name}`}</span>}
              </Heading>
              {spot !== undefined && (
                <Button variant="ghost" size="sm" onClick={() => { setSpot(undefined); }}>
                  Show everything
                </Button>
              )}
            </div>
            <LineChart
              data={progress(names, valueOf(measure), shown?.spread ?? 1)}
              series={[{ key: "value", label: shown?.label ?? "" }]}
              unit={shown?.unit ?? ""}
              className="h-56 [&_ul]:hidden"
            />
          </Stack>
          <Keyboard picked={spot?.name} onPick={setSpot} />
          <Grid columns={3} gap={6} className="items-start">
            <SpotTable title="Letters" name="Letter" spots={letters} picked={spot?.name} onPick={setSpot} />
            <SpotTable title="Combinations" name="Letters" spots={ofLength} picked={spot?.name} onPick={setSpot}>
              <SegmentedControl aria-label="Length of a combination" options={lengthChoices} value={length} onValueChange={setLength} />
            </SpotTable>
            <SpotTable title="Words" name="Word" spots={words} picked={spot?.name} onPick={setSpot} />
          </Grid>
        </Stack>
      </main>
    </div>
  );
}
