import { AppBar, Kbd, SegmentedControl, Switch, Text } from "@kit/ui";
import { useState } from "react";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
];
const lengths = ["30 s", "1 min", "2 min", "3 min", "4 min", "5 min", "Custom"].map((label) => ({ value: label, label }));
const lines = ["their house would never change after three", "small people begin another long story about", "water and light under the open mountain sky"];

function stay() {
  return undefined;
}

/** The typing screen with Enter at the end of a line; `typed` is how many letters are typed. */
export function EnterScreen({ typed }: { readonly typed: number }) {
  const [enter, setEnter] = useState(true);
  const started = typed > 0;
  const lookOf = (at: number) => {
    if (at < typed) return "text-text";
    return at === typed ? "-ml-0.5 border-l-2 border-accent text-text-muted" : "text-text-muted";
  };
  let start = 0;
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="test" onCurrentChange={stay} />
      <div className="mx-auto flex w-fit flex-col py-16">
        <div className="mb-9 flex justify-between">
          <span className={`flex h-10 items-center font-code text-[36px] tabular-nums ${started ? "text-accent" : "text-text-muted"}`}>
            {started ? "48" : "1:00"}
          </span>
          <div className={`flex h-10 items-center ${started ? "invisible" : ""}`}>
            <SegmentedControl aria-label="Length" options={lengths} defaultValue="1 min" />
          </div>
        </div>
        <div className="font-code text-[32px] leading-[60px] whitespace-pre">
          {lines.map((line) => {
            const first = start;
            start += line.length + 1;
            return (
              <div key={line}>
                {Array.from(line, (letter, at) => (
                  <span key={first + at} className={lookOf(first + at)}>
                    {letter}
                  </span>
                ))}
                <span className={`${lookOf(first + line.length)} ${enter ? "text-[24px]" : ""}`}>{enter ? "↵" : " "}</span>
              </div>
            );
          })}
        </div>
        <p className={`mt-6 text-center text-[13px] text-text-muted ${started ? "opacity-40" : ""}`}>
          {started ? "" : "Start typing · "}
          <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
        </p>
        <div className={`mt-5 flex items-center justify-center gap-2 ${started ? "invisible" : ""}`}>
          <Text>Enter at the end of a line</Text>
          <Switch aria-label="Enter at the end of a line" checked={enter} onCheckedChange={setEnter} />
        </div>
      </div>
    </div>
  );
}
