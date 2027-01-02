import { Button, SegmentedControl, Stack, Switch, Text } from "@kit/ui";
import { useState } from "react";
import { Frame } from "./frame";

const LAYOUTS = [
  { value: "qwerty", label: "QWERTY", rows: ["fjdksalgh", "rueiwotyqp", "vmcnbxz"], passed: "fjdks" },
  { value: "colemak", label: "Colemak", rows: ["tnseraiodh", "plfuwygjq", "vmckbxz"], passed: "tn" },
  { value: "colemak_dh", label: "Colemak-DH", rows: ["tnseraiogm", "plfuwybjq", "dhckvxz"], passed: "" },
  { value: "dvorak", label: "Dvorak", rows: ["uhetoansid", "pgcryfl", "kmjbxqwvz"], passed: "" },
] as const;
const COURSES = [["N-grams", 2, 196], ["Words", 0, 3], ["Numbers", 0, 13], ["Symbols", 0, 36]] as const;

function Tile({ name, passed = false }: { readonly name: string; readonly passed?: boolean }) {
  return (
    <button type="button" className={`cursor-pointer rounded-[10px] border border-border bg-surface px-1 py-2 text-center ${name.length > 5 ? "col-span-2" : ""}`}>
      <div className="font-code text-[18px]">{name}</div>
      <div className={`text-[12px] ${passed ? "text-success" : "text-text-muted"}`}>{passed ? "✓ passed" : "new"}</div>
    </button>
  );
}

function Course({ name, done, of, open = false }: { readonly name: string; readonly done: number; readonly of: number; readonly open?: boolean }) {
  return (
    <button type="button" className={`cursor-pointer rounded-[12px] border px-4 py-3 text-left ${open ? "border-accent bg-accent-soft" : "border-border bg-surface"}`}>
      <div className="font-medium">{name}</div>
      <div className="mt-1 text-[13px] text-text-muted">{`${String(done)} of ${String(of)} passed`}</div>
      <div className="mt-2 h-1 bg-border"><div className="h-1 bg-success" style={{ width: `${String((100 * done) / of)}%` }} /></div>
    </button>
  );
}

/** The course of letters with the choice of the layout; invented progress. */
export default function Screen() {
  const [chosen, setChosen] = useState<string>("colemak");
  const layout = LAYOUTS.find(({ value }) => value === chosen) ?? LAYOUTS[0];
  const next = Array.from(layout.rows.join("")).find((letter) => !layout.passed.includes(letter)) ?? "";
  return (
    <Frame>
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={6}>
          <div className="grid grid-cols-5 gap-3">
            <Course name="Letters" done={layout.passed.length} of={32} open />
            {COURSES.map(([name, done, of]) => <Course key={name} name={name} done={done} of={of} />)}
          </div>
          <div className="flex items-center gap-3">
            <Text tone="muted">Layout</Text>
            <SegmentedControl aria-label="Layout" options={LAYOUTS.map(({ value, label }) => ({ value, label }))} value={chosen} onValueChange={setChosen} />
          </div>
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-4">
              <Button size="lg">{`Continue: ${next}`}</Button>
              <Text tone="muted">or click any lesson</Text>
            </div>
            <div className="flex items-center gap-5">
              <span className="flex items-center gap-2"><Text>Pick several</Text><Switch aria-label="Pick several" /></span>
              <span className="flex items-center gap-2"><Text>Capitals</Text><Switch aria-label="Capitals" /></span>
            </div>
          </div>
          {["Home row", "Top row", "Bottom row"].map((title, at) => (
            <div key={title}>
              <Text size="small" tone="muted">{title}</Text>
              <div className="mt-2 grid grid-cols-11 gap-2">
                {Array.from(layout.rows[at] ?? "", (name) => <Tile key={name} name={name} passed={layout.passed.includes(name)} />)}
                <Tile name="mix" />
              </div>
            </div>
          ))}
          <div>
            <Text size="small" tone="muted">Together</Text>
            <div className="mt-2 grid grid-cols-11 gap-2">
              {["left hand", "right hand", "all letters"].map((name) => <Tile key={name} name={name} />)}
            </div>
          </div>
        </Stack>
      </main>
    </Frame>
  );
}
