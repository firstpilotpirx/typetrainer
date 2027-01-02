import { Kbd, SegmentedControl, Stepper, Switch } from "@kit/ui";
import { useEffect, useState } from "react";
import { Frame } from "./frame";
import { Keyboard } from "./keyboard";
import { GROUPS, keyOf, type Layout } from "./shapes";

const LINES = ["Blue bird about number bring table", "double Bring above board member best", "bubble Begin table cable Number back"];
const TEXT = LINES.join(" ");
const LAYOUTS = [["qwerty", "QWERTY"], ["colemak", "Colemak"], ["colemak_dh", "Colemak-DH"], ["dvorak", "Dvorak"]] as const;

interface Props {
  readonly typed?: number;
  readonly shown?: boolean;
  readonly start?: string;
  readonly startLayout?: Layout;
  readonly startHeld?: readonly (readonly [string, boolean])[];
}

/** A lesson with the keyboard below its text; type on your own keyboard to try it. */
export function Screen({ typed = 0, shown = true, start = "totem", startLayout = "colemak_dh", startHeld = [] }: Props) {
  const [at, setAt] = useState(typed);
  const [isOn, setOn] = useState(shown);
  const [board, setBoard] = useState(start);
  const [layout, setLayout] = useState<Layout>(startLayout);
  const [held, setHeld] = useState<ReadonlyMap<string, boolean>>(new Map(startHeld));
  const [wrong, setWrong] = useState<ReadonlySet<number>>(new Set());
  const started = at > 0;
  useEffect(() => {
    const codes = new Map<string, string>();
    const down = (event: KeyboardEvent) => {
      if (event.repeat || event.key.length !== 1 || event.metaKey || event.ctrlKey) return;
      event.preventDefault();
      const right = event.key === TEXT[at];
      const { key } = keyOf(event.key);
      codes.set(event.code, key);
      setHeld((now) => new Map(now).set(key, right));
      if (!right) setWrong((now) => new Set(now).add(at));
      setAt(at + 1);
    };
    const up = (event: KeyboardEvent) => {
      const { key } = keyOf(event.key);
      setHeld((now) => new Map([...now].filter(([name]) => name !== key)));
    };
    globalThis.addEventListener("keydown", down);
    globalThis.addEventListener("keyup", up);
    return () => { globalThis.removeEventListener("keydown", down); globalThis.removeEventListener("keyup", up); };
  }, [at]);
  let from = 0;
  return (
    <Frame>
      <div className="mx-auto flex w-fit flex-col items-center px-8 py-8">
        <div className="flex w-fit flex-col">
          <div className="mb-3 flex items-center justify-between gap-10">
            <span className={`font-code text-[36px] tabular-nums ${started ? "text-accent" : "text-text-muted"}`}>{started ? "12" : "0"}</span>
            <div className="flex items-center gap-5">
              <span className="font-code text-[28px] font-semibold">b</span>
              <Stepper steps={["Keys", "N-grams", "Words", "Mixed"].map((label, step) => ({ label, state: step < 3 ? "done" : "current" }))} />
            </div>
          </div>
          <div className="font-code text-[32px] leading-[60px] whitespace-pre">
            {LINES.map((line) => {
              const begin = from;
              from += line.length + 1;
              return <div key={line}>{Array.from(`${line} `, (letter, place) => {
                const where = begin + place;
                const look = where === at ? "rounded bg-accent text-on-accent" : where > at ? "text-text-muted" : wrong.has(where) ? "rounded bg-danger-soft text-danger" : "text-text";
                return <span key={where} className={look}>{letter}</span>;
              })}</div>;
            })}
          </div>
          <p className="mt-5 text-center text-[13px] text-text-muted">{started ? <><Kbd>Esc</Kbd> finish</> : <>Start typing · <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish</>}</p>
        </div>
        <div className="mt-5 flex flex-wrap items-center justify-center gap-x-6 gap-y-3">
          <span className="flex items-center gap-2 text-[13px]"><Switch aria-label="Keyboard" checked={isOn} onCheckedChange={setOn} />Keyboard</span>
          {!started && isOn && (
            <>
              <SegmentedControl aria-label="Layout" options={LAYOUTS.map(([value, label]) => ({ value, label }))} value={layout} onValueChange={(value) => { setLayout(value as Layout); }} />
              <select aria-label="Keyboard shape" value={board} onChange={(event) => { setBoard(event.currentTarget.value); }} className="h-10 rounded-[6px] border border-border bg-surface px-3 text-[13px] text-text">
                {GROUPS.map(([group, boards]) => <optgroup key={group} label={group}>{boards.map(([id, name]) => <option key={id} value={id}>{name}</option>)}</optgroup>)}
              </select>
            </>
          )}
          {!started && <span className="flex items-center gap-2 text-[13px]"><Switch aria-label="Enter at the end of a line" />Enter at the end of a line</span>}
        </div>
        {isOn && <div className="mt-5"><Keyboard board={board} layout={layout} next={TEXT[at]} held={held} /></div>}
      </div>
    </Frame>
  );
}
