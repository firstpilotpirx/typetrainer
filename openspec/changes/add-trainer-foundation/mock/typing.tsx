import { Kbd, Row, SegmentedControl, Stack, Text } from "@kit/ui";
import { useEffect, useState } from "react";

const lineLength = 44;
const shownLines = 3;

/** The text cut into lines at spaces, each with the place of its first letter. */
function linesOf(text: string): { start: number; line: string }[] {
  const lines: { start: number; line: string }[] = [];
  let start = 0;
  let line = "";
  for (const word of text.split(" ")) {
    if (line.length + word.length > lineLength) {
      lines.push({ start, line });
      start += line.length;
      line = "";
    }
    line += `${word} `;
  }
  return [...lines, { start, line }];
}

function lookOf(at: number, letter: string, typed: string, corrected: ReadonlySet<number>): string {
  if (at > typed.length) return "text-text-muted";
  if (at === typed.length) return "text-text-muted border-l-2 border-accent -ml-0.5";
  if (typed[at] !== letter) return "text-danger bg-danger-soft rounded-[4px]";
  return corrected.has(at) ? "text-text underline decoration-warning decoration-2 underline-offset-8" : "text-text";
}

interface TypingProps {
  readonly text: string;
  readonly typedFirst?: string;
  readonly correctedFirst?: readonly number[];
  readonly practice?: string;
  readonly onFinish: () => void;
}

/** The typing screen: nothing but the time left and the text. It takes real keys. */
export function Typing({ text, typedFirst = "", correctedFirst = [], practice, onFinish }: TypingProps) {
  const [length, setLength] = useState("60");
  const [typed, setTyped] = useState(typedFirst);
  const [corrected, setCorrected] = useState<ReadonlySet<number>>(new Set(correctedFirst));
  const [left, setLeft] = useState(typedFirst === "" ? 60 : 38);
  const [started, setStarted] = useState(typedFirst !== "");
  const [live, setLive] = useState(false);

  useEffect(() => {
    function press(event: KeyboardEvent) {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      if (event.key === "Tab") {
        event.preventDefault();
        setTyped("");
        setCorrected(new Set());
        setLeft(Number(length));
        setStarted(false);
        setLive(false);
      } else if (event.key === "Escape") onFinish();
      else if (event.key === "Backspace" && typed !== "") {
        const last = typed.length - 1;
        if (typed[last] !== text[last]) setCorrected(new Set([...corrected, last]));
        setTyped(typed.slice(0, -1));
      } else if (event.key.length === 1 && typed.length < text.length) {
        event.preventDefault();
        setTyped(typed + event.key);
        setStarted(true);
        setLive(true);
      }
    }
    globalThis.addEventListener("keydown", press);
    return () => {
      globalThis.removeEventListener("keydown", press);
    };
  }, [typed, corrected, text, length, onFinish]);

  useEffect(() => {
    if (!live) return undefined;
    const timer = setInterval(() => {
      setLeft((now) => Math.max(0, now - 1));
    }, 1000);
    return () => {
      clearInterval(timer);
    };
  }, [live]);

  useEffect(() => {
    if (live && left === 0) onFinish();
  }, [live, left, onFinish]);

  const lines = linesOf(text);
  const current = lines.findLastIndex(({ start }) => start <= typed.length);
  const first = Math.max(0, Math.min(current - 1, lines.length - shownLines));

  return (
    <div className="flex min-h-[620px] flex-col justify-center">
      <Stack gap={6} className="mx-auto w-fit">
        <Row className="h-10 items-center justify-between">
          <span className={`font-code text-[36px] tabular-nums ${started ? "text-accent" : "text-text-muted"}`}>{left}</span>
          {practice === undefined ? (
            <div className={started ? "opacity-0" : ""}>
              <SegmentedControl
                aria-label="Length of the test"
                options={[
                  { value: "60", label: "60 s" },
                  { value: "120", label: "120 s" },
                ]}
                value={length}
                onValueChange={(value) => {
                  setLength(value);
                  setLeft(Number(value));
                }}
              />
            </div>
          ) : (
            <Text tone="muted">
              Practice: <span className="font-code text-text">{practice}</span>
            </Text>
          )}
        </Row>
        <div className="font-code text-[32px] leading-[60px] whitespace-pre" aria-label="Text to type">
          {lines.slice(first, first + shownLines).map(({ start, line }) => (
            <div key={start}>
              {[...line].map((letter, at) => (
                <span key={start + at} className={lookOf(start + at, letter, typed, corrected)}>
                  {letter}
                </span>
              ))}
            </div>
          ))}
        </div>
        <Row gap={6} className={`justify-center ${started ? "opacity-40" : ""}`}>
          <Text size="small" tone="muted">
            {started ? "" : "Start typing · "}
            <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
          </Text>
        </Row>
      </Stack>
    </div>
  );
}
