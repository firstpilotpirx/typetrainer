import { Button, SegmentedControl, Stack, Text } from "@kit/ui";
import { useState } from "react";
import { mistakes, type Spot } from "./data";
import { Frame, options, stay } from "./frame";

const kinds = ["All", "Letters", "Combinations", "Words", "Numbers", "Symbols"];
const inAll = ["Letters", "Combinations", "Words"];

function Card({ spot }: { readonly spot: Spot }) {
  return (
    <div className="rounded-[10px] border border-border bg-surface px-4 py-2 text-center">
      <div className="font-code text-[18px]">{spot.name}</div>
      <div className="text-[12px] text-danger">{`${String(spot.right)} %`}</div>
    </div>
  );
}

/** Practice with My mistakes chosen: the trainer picks what to train. */
export function Choice({ onStart = stay }: { readonly onStart?: () => void }) {
  const [kind, setKind] = useState("All");
  const shown = kind === "All" ? inAll : [kind];
  return (
    <Frame>
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={4}>
          <div>
            <SegmentedControl aria-label="Practice" options={options(["Full practice", "My mistakes"])} defaultValue="My mistakes" />
          </div>
          <div>
            <SegmentedControl aria-label="Which mistakes" options={options(kinds)} value={kind} onValueChange={setKind} />
          </div>
          <div className="flex flex-wrap gap-8 py-2">
            {shown.map((title) => (
              <div key={title}>
                <Text size="small" tone="muted">{title}</Text>
                <div className="mt-2 flex gap-2">
                  {(mistakes[title] ?? []).map((spot) => (
                    <Card key={spot.name} spot={spot} />
                  ))}
                </div>
              </div>
            ))}
          </div>
          <div className="flex items-center gap-3">
            <Button size="lg" onClick={onStart}>Start</Button>
            <Text tone="muted">Each mistake goes from keys to words. A line with few mistakes opens the next step.</Text>
          </div>
        </Stack>
      </main>
    </Frame>
  );
}

export default function Screen() {
  return <Choice />;
}
