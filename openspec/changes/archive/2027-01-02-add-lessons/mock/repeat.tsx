import { Button, SegmentedControl, Stack, Text } from "@kit/ui";
import { Frame } from "./frame";

const kinds = ["All", "Letters", "Combinations", "Words", "Numbers", "Symbols"].map((label) => ({ value: label, label }));
const mistakes = [
  ["Letters", [["d", 88], ["b", 90]]],
  ["Combinations", [["ght", 81], ["ou", 86]]],
  ["Words", [["through", 60], ["probably", 71]]],
] as const;

/** Repeat: the former My mistakes in a place of its own. */
export default function Repeat() {
  return (
    <Frame place="Repeat">
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={4}>
          <div><SegmentedControl aria-label="Which mistakes" options={kinds} defaultValue="All" /></div>
          <div className="flex flex-wrap gap-8 py-2">
            {mistakes.map(([title, spots]) => (
              <div key={title}>
                <Text size="small" tone="muted">{title}</Text>
                <div className="mt-2 flex gap-2">
                  {spots.map(([name, right]) => (
                    <div key={name} className="rounded-[10px] border border-border bg-surface px-4 py-2 text-center">
                      <div className="font-code text-[18px]">{name}</div>
                      <div className="text-[12px] text-danger">{`${String(right)} %`}</div>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
          <div className="flex items-center gap-3">
            <Button size="lg">Start</Button>
            <Text tone="muted">Each mistake goes from keys to words. A line with few mistakes opens the next step.</Text>
          </div>
        </Stack>
      </main>
    </Frame>
  );
}
