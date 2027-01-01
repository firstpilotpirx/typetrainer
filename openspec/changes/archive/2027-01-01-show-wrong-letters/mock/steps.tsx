import { AppBar, Kbd, Stepper } from "@kit/ui";

const places = ["Test", "Practice", "Statistics"].map((label) => ({ id: label.toLowerCase(), label }));
const steps = ["Keys", "Combinations", "Words", "Mixed"];
const lines = ["able best about number problem table job", "job rob object robot global obey hobby", "about the best time number each because"];
const typed = 16;
/** The typed letter by the place it stands in. */
const wrong: ReadonlyMap<number, string> = new Map([[7, "x"]]);
const now = 2;

function stay() {
  return undefined;
}

function stateOf(at: number) {
  if (at < now) return "done" as const;
  return at === now ? ("current" as const) : ("waiting" as const);
}

function lookOf(line: number, at: number) {
  if (line > 0 || at > typed) return "text-text-muted";
  if (at === typed) return "-ml-0.5 border-l-2 border-accent text-text-muted";
  return wrong.has(at) ? "relative rounded-[4px] bg-danger-soft text-danger" : "text-text";
}

/** Practice by steps: the typed letter stands small below the expected one. */
export default function Steps() {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="practice" onCurrentChange={stay} />
      <div className="mx-auto flex w-fit flex-col py-14">
        <div className="mb-8 flex items-center justify-between gap-10">
          <span className="font-code text-[36px] text-accent tabular-nums">3:42</span>
          <div className="flex items-center gap-5">
            <span className="font-code text-[28px] font-semibold">b</span>
            <Stepper steps={steps.map((label, at) => ({ label, state: stateOf(at) }))} />
          </div>
        </div>
        <div className="font-code text-[32px] leading-[60px] whitespace-pre">
          {lines.map((line, row) => (
            <div key={line}>
              {Array.from(line, (letter, at) => (
                <span key={at} className={lookOf(row, at)}>
                  {letter}
                  {row === 0 && wrong.has(at) && (
                    <span className="absolute inset-x-0 top-full text-center text-[18px] leading-[20px] text-danger">
                      {wrong.get(at)}
                    </span>
                  )}
                </span>
              ))}
            </div>
          ))}
        </div>
        <p className="mt-6 text-center text-[13px] text-text-muted">
          Last line 97 % · <Kbd>Esc</Kbd> finish
        </p>
      </div>
    </div>
  );
}
