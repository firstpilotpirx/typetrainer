import { AppBar, Button, SegmentedControl, Stack, Switch, Text } from "@kit/ui";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
];
const options = (labels: readonly string[]) => labels.map((label) => ({ value: label, label }));
const kinds = options(["Letters", "Combinations", "Words", "Numbers", "Symbols"]);
const shown = {
  Letters: { groups: ["All", "Top row", "Home row", "Bottom row", "Left hand", "Right hand"], group: "Home row", items: "asdfghjkl" },
  Symbols: { groups: ["All", "Punctuation", "Brackets", "Signs"], group: "Brackets", items: "()[]{}<>" },
} as const;
const ways = options(["Random", "My mistakes"]);

function stay() {
  return undefined;
}

/** The Practice page with Random chosen, in the layout of My mistakes. */
export function RandomScreen({ kind }: { readonly kind: keyof typeof shown }) {
  const { groups, group, items } = shown[kind];
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="practice" onCurrentChange={stay} />
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={4}>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SegmentedControl aria-label="What" options={kinds} defaultValue={kind} />
            {kind === "Letters" && (
            <div className="flex items-center gap-2">
              <Text>Capitals</Text>
              <Switch aria-label="Capitals" defaultChecked />
            </div>
            )}
          </div>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SegmentedControl aria-label="Group" options={options(groups)} defaultValue={group} />
            <SegmentedControl aria-label="How" options={ways} defaultValue="Random" />
          </div>
          <div className="grid grid-cols-10 gap-2">
            {Array.from(items, (letter) => (
              <button key={letter} type="button" className="cursor-pointer rounded-[10px] border border-border bg-surface px-2 py-2 text-center font-code text-[18px]">
                {letter}
              </button>
            ))}
          </div>
          <div className="flex items-center gap-3">
            <Button size="lg">Start</Button>
            <Text tone="muted">Random from this group; click to choose only some</Text>
          </div>
        </Stack>
      </main>
    </div>
  );
}
