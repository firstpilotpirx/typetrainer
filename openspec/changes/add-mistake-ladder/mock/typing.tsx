import { Kbd, Stepper } from "@kit/ui";
import { steps } from "./data";
import { Frame, stay } from "./frame";

const lines = ["able best about number problem table job", "job rob object robot global obey hobby", "about the best time number each because"];
const typed = 16;
const wrong = [7];
const now = 2;

function stateOf(at: number) {
  if (at < now) return "done" as const;
  return at === now ? ("current" as const) : ("waiting" as const);
}

function lookOf(line: number, at: number) {
  if (line > 0 || at > typed) return "text-text-muted";
  if (at === typed) return "-ml-0.5 border-l-2 border-accent text-text-muted";
  return wrong.includes(at) ? "text-danger" : "text-text";
}

/** The typing screen of the ladder: what is trained now and at which step. */
export function Typing({ onEnd = stay }: { readonly onEnd?: () => void }) {
  return (
    <Frame>
      <div className="mx-auto flex w-fit cursor-pointer flex-col py-14" onClick={onEnd}>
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
                <span key={at} className={lookOf(row, at)}>{letter}</span>
              ))}
            </div>
          ))}
        </div>
        <p className="mt-6 text-center text-[13px] text-text-muted">
          Last line 97 % · <Kbd>Esc</Kbd> finish
        </p>
      </div>
    </Frame>
  );
}

export default function Screen() {
  return <Typing />;
}
