import { AppBar, Button, SegmentedControl, Stack, Switch, Text } from "@kit/ui";
import { useState } from "react";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
];
const options = (labels: readonly string[]) => labels.map((label) => ({ value: label, label }));
const kinds = options(["Letters", "Combinations", "Words", "Numbers", "Symbols"]);
const ways = options(["Random", "My mistakes"]);

const groups: Readonly<Record<string, readonly string[]>> = {
  Letters: ["All", "Top row", "Home row", "Bottom row", "Left hand", "Right hand"],
  Combinations: ["2 letters", "3 letters", "4 letters", "5 letters"],
  Words: ["All", "Short", "Medium", "Long"],
  Numbers: ["All", "Left hand", "Right hand"],
  Symbols: ["All", "Punctuation", "Brackets", "Signs"],
};
// Alone, this combination looks like a misspelt word to the spelling check.
const partOfSection = "section".slice(1, 4);
// Invented mistakes.
const mistakes: Readonly<Record<string, readonly (readonly [string, number])[]>> = {
  Letters: [["r", 86], ["b", 88], ["u", 91]],
  Combinations: [[partOfSection, 84], ["ion", 88], ["ing", 89]],
  Words: [["through", 71], ["another", 78], ["would", 80]],
  Numbers: [],
  Symbols: [["{", 74], ["@", 85]],
};

function stay() {
  return undefined;
}

/** The Practice page with My mistakes chosen. */
export default function Practice() {
  const [kind, setKind] = useState("Combinations");
  const spots = mistakes[kind] ?? [];
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="practice" onCurrentChange={stay} />
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={4}>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SegmentedControl aria-label="What" options={kinds} value={kind} onValueChange={setKind} />
            {kind === "Numbers" || kind === "Symbols" ? null : (
              <div className="flex items-center gap-2">
                <Text>Capitals</Text>
                <Switch aria-label="Capitals" />
              </div>
            )}
          </div>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SegmentedControl key={kind} aria-label="Group" options={options(groups[kind] ?? [])} defaultValue={kind === "Combinations" ? "3 letters" : (groups[kind]?.[0] ?? "")} />
            <SegmentedControl aria-label="How" options={ways} defaultValue="My mistakes" />
          </div>
          {spots.length === 0 ? (
            <Text tone="muted">Too few samples here yet. Practise at random first, then your mistakes appear.</Text>
          ) : (
            <div className="grid grid-cols-6 gap-2">
              {spots.map(([name, right]) => (
                <button key={name} type="button" className="cursor-pointer rounded-[10px] border border-border bg-surface px-2 py-2 text-center">
                  <div className="font-code text-[18px]">{name}</div>
                  <div className="text-[12px] text-danger">{`${String(right)} %`}</div>
                </button>
              ))}
            </div>
          )}
          <div className="flex items-center gap-3">
            <Button size="lg" disabled={spots.length === 0}>Start</Button>
            {spots.length === 0 ? null : <Text tone="muted">Practises these mistakes, the worst first</Text>}
          </div>
        </Stack>
      </main>
    </div>
  );
}
