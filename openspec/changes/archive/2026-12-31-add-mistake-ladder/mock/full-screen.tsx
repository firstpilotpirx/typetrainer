import { Button, SegmentedControl, Stack, Switch, Text } from "@kit/ui";
import { Frame, options } from "./frame";

const kinds = options(["Letters", "Combinations", "Words", "Numbers", "Symbols"]);
const shown = {
  Letters: { groups: ["All", "Top row", "Home row", "Bottom row", "Left hand", "Right hand"], group: "Home row", items: "asdfghjkl" },
  Symbols: { groups: ["All", "Punctuation", "Brackets", "Signs"], group: "Brackets", items: "()[]{}<>" },
} as const;

/** Practice with Full practice chosen: as before, with the switch of the mode on top. */
export function FullScreen({ kind }: { readonly kind: keyof typeof shown }) {
  const { groups, group, items } = shown[kind];
  return (
    <Frame>
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={4}>
          <div>
            <SegmentedControl aria-label="Practice" options={options(["Full practice", "My mistakes"])} defaultValue="Full practice" />
          </div>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SegmentedControl aria-label="What" options={kinds} defaultValue={kind} />
            {kind === "Letters" && (
              <div className="flex items-center gap-2">
                <Text>Capitals</Text>
                <Switch aria-label="Capitals" defaultChecked />
              </div>
            )}
          </div>
          <div>
            <SegmentedControl aria-label="Group" options={options(groups)} defaultValue={group} />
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
    </Frame>
  );
}
