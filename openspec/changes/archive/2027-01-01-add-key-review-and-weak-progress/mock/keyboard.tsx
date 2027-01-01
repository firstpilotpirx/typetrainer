import { Heading, Row, SegmentedControl, Select, Stack, Text } from "@kit/ui";
import { useState } from "react";
import { letters, type Spot } from "./statistics-data";

type Board = "standard" | "3x5" | "3x6" | "4x6";
type Layout = "qwerty" | "colemak" | "colemak-dh";
type Shown = "accuracy" | "speed";

const boards = [
  { value: "standard", label: "Standard" },
  { value: "3x5", label: "Dactyl 3×5" },
  { value: "3x6", label: "Dactyl 3×6" },
  { value: "4x6", label: "Dactyl 4×6" },
];
const layoutChoices = [
  { value: "qwerty", label: "QWERTY" },
  { value: "colemak", label: "Colemak" },
  { value: "colemak-dh", label: "Colemak-DH" },
];
const shownChoices = [
  { value: "accuracy", label: "Accuracy" },
  { value: "speed", label: "Speed" },
];
/** Ten keys a row; the standard keyboard adds the keys right of them. */
const layouts: Record<Layout, readonly string[]> = {
  qwerty: ["qwertyuiop", "asdfghjkl;", "zxcvbnm,./"],
  colemak: ["qwfpgjluy;", "arstdhneio", "zxcvbkm,./"],
  "colemak-dh": ["qwfpbjluy;", "arstgmneio", "zxcdvkh,./"],
};
const KEY = 52;
const GAP = 6;
/** How far each column of the left half stands down, from the outer to the inner one. */
const stagger = [26, 22, 8, 0, 8, 14];

/** 0 for a good key, 1 for the worst one. */
function weakness(spot: Spot, shown: Shown) {
  const share = shown === "accuracy" ? (98 - spot.accuracy) / 12 : (55 - spot.speed) / 30;
  return Math.max(0, Math.min(1, share));
}

interface KeyProps {
  readonly spots: ReadonlyMap<string, Spot>;
  readonly name: string;
  readonly shown: Shown;
  readonly picked: string | undefined;
  readonly onPick: (spot: Spot) => void;
  readonly wide?: number;
}

function Key({ name, spots, shown, picked, onPick, wide = 1 }: KeyProps) {
  const spot = spots.get(name);
  const width = KEY * wide + GAP * (wide - 1);
  if (spot === undefined) {
    return (
      <div style={{ width, height: KEY }} className="flex shrink-0 items-center justify-center rounded-[8px] border border-border font-code text-[16px] text-text-muted opacity-60">
        {name}
      </div>
    );
  }
  const tint = Math.round(weakness(spot, shown) * 70);
  return (
    <button
      type="button"
      onClick={() => { onPick(spot); }}
      aria-label={`${name}: ${String(spot.accuracy)} %, ${String(spot.speed)} wpm`}
      style={{ width, height: KEY, background: `color-mix(in srgb, var(--color-danger) ${String(tint)}%, var(--color-surface))` }}
      className={`flex shrink-0 cursor-pointer flex-col items-center justify-center rounded-[8px] border ${picked === name ? "border-accent" : "border-border"}`}
    >
      <span className="font-code text-[18px] leading-none font-semibold">{name}</span>
      <span className="mt-1 text-[11px] leading-none tabular-nums">{shown === "accuracy" ? `${String(spot.accuracy)} %` : spot.speed}</span>
    </button>
  );
}

type Rest = Omit<KeyProps, "name" | "wide">;

function Standard({ rows, ...rest }: Rest & { readonly rows: readonly string[] }) {
  const ends = ["[]", "'", ""];
  return (
    <div className="flex flex-col" style={{ gap: GAP }}>
      {rows.map((row, at) => (
        <div key={row} className="flex" style={{ gap: GAP, marginLeft: [0, 15, 42][at] }}>
          {Array.from(row + (ends[at] ?? "")).map((name) => <Key key={name} name={name} {...rest} />)}
        </div>
      ))}
      <div style={{ marginLeft: 190 }}><Key name="" wide={6} {...rest} /></div>
    </div>
  );
}

function Half({ rows, right, ...rest }: Rest & { readonly rows: readonly string[]; readonly right: boolean }) {
  const columns = rows[0]?.length ?? 5;
  const downs = right ? [...stagger].reverse() : stagger;
  const from = right ? 0 : stagger.length - columns;
  const pad = (columns - 3) * (KEY + GAP) + 24;
  return (
    <div>
      <div className="flex" style={{ gap: GAP }}>
        {Array.from({ length: columns }, (_, column) => (
          <div key={column} className="flex flex-col" style={{ gap: GAP, marginTop: downs[from + column] }}>
            {rows.map((row, at) => <Key key={at} name={(row[column] ?? "").trim()} {...rest} />)}
          </div>
        ))}
      </div>
      <div className="mt-3 flex" style={{ gap: GAP, [right ? "marginRight" : "marginLeft"]: pad, justifyContent: right ? "flex-start" : "flex-end", transform: `translateX(${right ? "-40px" : "40px"})` }}>
        {[0, 1, 2].map((at) => (
          <div key={at} style={{ marginTop: (right ? 2 - at : at) * 8 }}><Key name="" {...rest} /></div>
        ))}
      </div>
    </div>
  );
}

function Dactyl({ rows, board, ...rest }: Rest & { readonly rows: readonly string[]; readonly board: Board }) {
  const wide = board !== "3x5";
  const lefts = rows.map((row) => (wide ? " " : "") + row.slice(0, 5));
  const rights = rows.map((row) => row.slice(5) + (wide ? " " : ""));
  if (board === "4x6") {
    lefts.unshift(" 12345");
    rights.unshift("67890 ");
  }
  return (
    <div className="flex justify-center" style={{ gap: 96 }}>
      <Half rows={lefts} right={false} {...rest} />
      <Half rows={rights} right {...rest} />
    </div>
  );
}

interface Props {
  readonly picked?: string | undefined;
  readonly onPick: (spot: Spot) => void;
  readonly hint?: string;
  readonly spots?: readonly Spot[];
  readonly start?: Board;
  readonly startLayout?: Layout;
}

/** Every letter at its place on the user's keyboard; the redder, the weaker. */
export function Keyboard({ picked, onPick, spots = letters, hint = "Click a letter to see its progress.", start = "3x5", startLayout = "colemak" }: Props) {
  const [board, setBoard] = useState<Board>(start);
  const [layout, setLayout] = useState<Layout>(startLayout);
  const [shown, setShown] = useState<Shown>("accuracy");
  const rest = { spots: new Map(spots.map((spot) => [spot.name, spot])), shown, picked, onPick };
  return (
    <Stack gap={3}>
      <Row className="justify-between">
        <Heading level={2}>Keyboard</Heading>
        <Row gap={3}>
          <SegmentedControl aria-label="What the colour shows" options={shownChoices} value={shown} onValueChange={(value) => { setShown(value as Shown); }} />
          <SegmentedControl aria-label="Layout" options={layoutChoices} value={layout} onValueChange={(value) => { setLayout(value as Layout); }} />
          <div className="w-36"><Select aria-label="Keyboard" options={boards} value={board} onValueChange={(value) => { setBoard(value as Board); }} /></div>
        </Row>
      </Row>
      <div className="flex justify-center rounded-[12px] border border-border px-6 pt-7 pb-6">
        {board === "standard" ? <Standard rows={layouts[layout]} {...rest} /> : <Dactyl rows={layouts[layout]} board={board} {...rest} />}
      </div>
      <Text size="small" tone="muted">{`The redder a key, the weaker the letter. ${hint}`}</Text>
    </Stack>
  );
}
