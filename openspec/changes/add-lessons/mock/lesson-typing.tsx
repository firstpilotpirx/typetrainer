import { Kbd, Stepper } from "@kit/ui";
import { Frame, stay } from "./frame";

const steps = ["Keys", "Combinations", "Words", "Mixed"];
const lines = ["last small data area camera alarm salad", "about around table again animal vary plan", "always company national capital data have"];
const typed = 16;
const now = 2;

function lookOf(line: number, at: number) {
  if (line > 0 || at > typed) return "text-text-muted";
  return at === typed ? "-ml-0.5 border-l-2 border-accent text-text-muted" : "text-text";
}

/** The typing screen of a lesson: the time that has passed, and its steps. */
export function LessonTyping({ onEnd = stay }: { readonly onEnd?: () => void }) {
  return (
    <Frame>
      <div className="mx-auto flex w-fit cursor-pointer flex-col py-14" onClick={onEnd}>
        <div className="mb-8 flex items-center justify-between gap-10">
          <span className="font-code text-[36px] text-accent tabular-nums">1:10</span>
          <div className="flex items-center gap-5">
            <span className="font-code text-[28px] font-semibold">a</span>
            <Stepper steps={steps.map((label, at) => ({ label, state: at < now ? "done" : at === now ? "current" : "waiting" }))} />
          </div>
        </div>
        <div className="font-code text-[32px] leading-[60px] whitespace-pre">
          {lines.map((line, row) => (
            <div key={line}>{Array.from(line, (letter, at) => <span key={at} className={lookOf(row, at)}>{letter}</span>)}</div>
          ))}
        </div>
        <p className="mt-6 text-center text-[13px] text-text-muted">Last line 97 % · <Kbd>Esc</Kbd> finish</p>
      </div>
    </Frame>
  );
}

export default function Screen() {
  return <LessonTyping />;
}
