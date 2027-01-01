import { LineChart } from "@kit/charts";
import { AppBar, Button, Grid, Heading, Row, SegmentedControl, Stack, Table, type TableColumn, Text } from "@kit/ui";
import { type ReactNode, useState } from "react";
import { days, kinds, type Mistake, mistakes, shares, type TestRow, tests, text, type WeakSpot } from "./data";

export type View = "typing" | "weak" | "tests" | "review";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "statistics", label: "Statistics" },
];
const views = [
  { value: "typing", label: "Typing" },
  { value: "weak", label: "Weak spots" },
  { value: "tests", label: "History" },
];
const periods = ["Day", "Week", "Month", "Year", "All time"].map((label) => ({ value: label, label }));
const kindChoices = ["Tests", "Practice"].map((label) => ({ value: label, label }));
const MONO = "font-code text-[18px] font-semibold";

function stay() {
  return undefined;
}

function Number_({ label, value, note }: { readonly label: string; readonly value: string; readonly note?: string }) {
  return (
    <div>
      <Text tone="muted">{label}</Text>
      <div className="mt-1 font-code text-[32px] leading-none font-semibold tabular-nums">{value}</div>
      {note !== undefined && <Text size="small" tone="muted" className="mt-2">{note}</Text>}
    </div>
  );
}

const STATE_LOOK: Record<WeakSpot["state"], string> = {
  Learned: "text-success", Better: "text-success", Same: "text-text-muted", Worse: "text-danger", New: "text-danger",
};
const STATE_SIGN: Record<WeakSpot["state"], string> = { Learned: "✓", Better: "↑", Same: "=", Worse: "↓", New: "+" };

function Weak() {
  const [id, setId] = useState("letters");
  const [spot, setSpot] = useState<WeakSpot>();
  const kind = kinds.find((one) => one.id === id) ?? kinds[0];
  if (kind === undefined) return null;
  const columns: TableColumn<WeakSpot>[] = [
    {
      accessorKey: "name", header: kind.column,
      cell: ({ row }) => (
        <button type="button" onClick={() => { setSpot(row.original); }} className={`cursor-pointer ${MONO} hover:text-accent ${spot?.name === row.original.name ? "text-accent" : ""}`}>
          {row.original.name}
        </button>
      ),
    },
    { accessorKey: "then", header: "Right then", cell: ({ row }) => <span className="text-text-muted tabular-nums">{`${String(row.original.then)} %`}</span> },
    { accessorKey: "now", header: "Right now", cell: ({ row }) => <span className="tabular-nums">{`${String(row.original.now)} %`}</span> },
    {
      accessorKey: "state", header: "Progress",
      cell: ({ row }) => <span className={`font-medium ${STATE_LOOK[row.original.state]}`}>{`${STATE_SIGN[row.original.state]} ${row.original.state}`}</span>,
    },
  ];
  return (
    <>
      <Grid columns={3} gap={4}>
        {kinds.map((one) => (
          <button
            key={one.id} type="button" aria-pressed={one.id === id}
            onClick={() => { setId(one.id); setSpot(undefined); }}
            className={`cursor-pointer rounded-[12px] border bg-surface px-5 py-4 text-left ${one.id === id ? "border-accent" : "border-border hover:bg-surface-hover"}`}
          >
            <Text tone="muted">{one.label}</Text>
            <div className="mt-1 font-code text-[44px] leading-none font-semibold tabular-nums">
              {one.line.at(-1)}
              <span className="ml-2 text-[18px] font-normal text-text-muted">weak now</span>
            </div>
            <div className="mt-2 flex gap-4 text-[13px] font-medium">
              <span className="text-success">{`✓ ${String(one.learned)} learned`}</span>
              <span className="text-danger">{`+ ${String(one.fresh)} new`}</span>
            </div>
          </button>
        ))}
      </Grid>
      <Stack gap={3}>
        <div className="flex h-8 items-center gap-3">
          <Heading level={2}>
            {spot === undefined ? `Weak ${kind.one}` : "Right"}
            {spot !== undefined && <span className="font-code text-accent">{` ${spot.name}`}</span>}
          </Heading>
          {spot !== undefined && <Button variant="ghost" size="sm" onClick={() => { setSpot(undefined); }}>{`All weak ${kind.one}`}</Button>}
        </div>
        <LineChart
          data={spot === undefined ? days.map((name, at) => ({ name, value: kind.line[at] ?? 0 })) : shares(spot)}
          series={[{ key: "value", label: spot === undefined ? "Weak" : "Right" }]}
          unit={spot === undefined ? "" : "%"}
          className="h-56 [&_ul]:hidden"
        />
      </Stack>
      <Stack gap={3}>
        <Table columns={columns} rows={kind.spots} aria-label={`Weak ${kind.one}`} />
        <Text size="small" tone="muted">Then: when the month began. Now: the last 3 days you typed it. Tests and practice count together. Click one to see its line.</Text>
      </Stack>
    </>
  );
}

function Tests({ onOpen }: { readonly onOpen: () => void }) {
  const columns: TableColumn<TestRow>[] = [
    {
      accessorKey: "at", header: "Test",
      cell: ({ row }) => <button type="button" onClick={onOpen} className="cursor-pointer font-medium hover:text-accent">{row.original.at}</button>,
    },
    { accessorKey: "length", header: "Length" },
    { accessorKey: "speed", header: "Speed", cell: ({ row }) => `${String(row.original.speed)} wpm` },
    { accessorKey: "accuracy", header: "Accuracy", cell: ({ row }) => `${String(row.original.accuracy)} %` },
    { accessorKey: "mistakes", header: "Mistakes" },
    { accessorKey: "left", header: "Left wrong", cell: ({ row }) => <span className={row.original.left > 0 ? "text-danger" : ""}>{row.original.left}</span> },
  ];
  return (
    <>
      <div className="flex flex-wrap gap-x-12 gap-y-4">
        <Number_ label="Mistakes" value="1312" />
        <Number_ label="Corrected" value="1190" note="91 % of them" />
        <Number_ label="Left wrong" value="122" />
        <Number_ label="Erased letters" value="2046" />
        <Number_ label="Time on corrections" value="14 min" note="8 % of the typing" />
      </div>
      <Stack gap={3}>
        <Table columns={columns} rows={tests} aria-label="Tests" />
        <Text size="small" tone="muted">Click a test to see every mistake and correction in it.</Text>
      </Stack>
    </>
  );
}

function Typed() {
  return (
    <p className="font-code text-[22px] leading-[1.9]">
      {text.split(/(\[.\]|\{.\})/).map((part, at) => {
        const key = `${String(at)}${part}`;
        if (part.startsWith("[")) return <span key={key} className="border-b-2 border-accent text-accent">{part[1]}</span>;
        if (part.startsWith("{")) return <span key={key} className="border-b-2 border-danger text-danger">{part[1]}</span>;
        return <span key={key}>{part}</span>;
      })}
    </p>
  );
}

function Review({ onBack }: { readonly onBack: () => void }) {
  const columns: TableColumn<Mistake>[] = [
    {
      accessorKey: "word", header: "Word",
      cell: ({ row: { original: { word, at, fixed } } }) => (
        <span className={MONO}>{word.slice(0, at)}<span className={fixed ? "text-accent" : "text-danger"}>{word[at]}</span>{word.slice(at + 1)}</span>
      ),
    },
    {
      accessorKey: "typed", header: "Needed → typed",
      cell: ({ row: { original: { word, at, typed } } }) => <span className={MONO}>{word[at]}<span className="mx-2 font-normal text-text-muted">→</span><span className="text-danger">{typed}</span></span>,
    },
    { accessorKey: "erased", header: "Erased letters" },
    { accessorKey: "fixed", header: "End", cell: ({ row }) => <span className={`font-medium ${row.original.fixed ? "text-accent" : "text-danger"}`}>{row.original.fixed ? "Corrected" : "Left wrong"}</span> },
  ];
  return (
    <>
      <Row className="items-center justify-between">
        <Row gap={4} className="items-center">
          <Button variant="secondary" size="sm" onClick={onBack}>← All tests</Button>
          <Heading level={2}>Jun 30, 18:10</Heading>
        </Row>
        <Text tone="muted">1 min · 49 wpm · 95 %</Text>
      </Row>
      <div className="flex flex-wrap gap-x-12 gap-y-4">
        <Number_ label="Mistakes" value="6" />
        <Number_ label="Corrected" value="5" />
        <Number_ label="Left wrong" value="1" />
        <Number_ label="Erased letters" value="8" />
        <Number_ label="Time on corrections" value="4 s" />
      </div>
      <Stack gap={3}>
        <Typed />
        <Row gap={6}>
          <Text size="small" tone="muted"><span className="border-b-2 border-accent text-accent">a</span> corrected</Text>
          <Text size="small" tone="muted"><span className="border-b-2 border-danger text-danger">a</span> left wrong</Text>
        </Row>
      </Stack>
      <Stack gap={3}>
        <Heading level={2}>Mistakes</Heading>
        <Table columns={columns} rows={mistakes} aria-label="Mistakes" />
      </Stack>
    </>
  );
}

function Frame({ children }: { readonly children: ReactNode }) {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="statistics" onCurrentChange={stay} />
      <main className="px-8"><Stack gap={8} className="mx-auto max-w-5xl py-8">{children}</Stack></main>
    </div>
  );
}

/** The Statistics page with its views; `typing` stays the page of today. */
export function Screen({ first }: { readonly first: View }) {
  const [view, setView] = useState<View>(first);
  const [period, setPeriod] = useState("Month");
  const [of, setOf] = useState("Tests");
  const show = (next: string) => { setView(next as View); };
  if (view === "review") return <Frame><Review onBack={() => { setView("tests"); }} /></Frame>;
  return (
    <Frame>
      <SegmentedControl aria-label="View" options={views} value={view} onValueChange={show} className="self-start" />
      <Row className="justify-between">
        <SegmentedControl aria-label="Period" options={periods} value={period} onValueChange={setPeriod} />
        {view !== "weak" && (
          <Row gap={4}>
            <Text tone="muted">168 tests</Text>
            <SegmentedControl aria-label="What is counted" options={kindChoices} value={of} onValueChange={setOf} />
          </Row>
        )}
      </Row>
      {view === "typing" && <Text tone="muted">The page of today stays here unchanged: speed, accuracy, consistency, keyboard and the three tables.</Text>}
      {view === "weak" && <Weak />}
      {view === "tests" && <Tests onOpen={() => { setView("review"); }} />}
    </Frame>
  );
}
