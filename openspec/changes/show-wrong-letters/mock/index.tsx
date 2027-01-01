import { AppBar, Kbd } from "@kit/ui";

const places = ["Test", "Practice", "Statistics"].map((label) => ({ id: label.toLowerCase(), label }));
const lines = [
  "their house would never change after three",
  "other people learned the story because every",
  "small letter still matters when the water",
];
const cursor = 41;
const corrected: readonly number[] = [8, 14, 25];
/** The typed letter by the place it stands in; "␣" is a typed space. */
const wrong: ReadonlyMap<number, string> = new Map([
  [21, "␣"],
  [34, "w"],
]);

function stay() {
  return undefined;
}

function lookOf(line: number, at: number) {
  if (line > 0 || at > cursor) return "text-text-muted";
  if (at === cursor) return "-ml-0.5 border-l-2 border-accent text-text-muted";
  if (wrong.has(at)) return "relative rounded-[4px] bg-danger-soft text-danger";
  return corrected.includes(at)
    ? "text-text underline decoration-warning decoration-2 underline-offset-8"
    : "text-text";
}

/** The typing screen: the typed letter stands small below the expected one. */
export default function Typing() {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="test" onCurrentChange={stay} />
      <div className="mx-auto flex w-fit flex-col py-14">
        <span className="mb-8 font-code text-[36px] text-accent tabular-nums">38</span>
        <div className="font-code text-[32px] leading-[60px] whitespace-pre">
          {lines.map((line, row) => (
            <div key={line}>
              {Array.from(line, (letter, at) => (
                <span key={at} className={lookOf(row, at)}>
                  {letter}
                  {row === 0 && wrong.has(at) && (
                    <span
                      className={`absolute inset-x-0 top-full text-center text-danger ${wrong.get(at) === "␣" ? "text-[24px] leading-[10px]" : "text-[18px] leading-[20px]"}`}
                    >
                      {wrong.get(at)}
                    </span>
                  )}
                </span>
              ))}
            </div>
          ))}
        </div>
        <p className="mt-6 text-center text-[12px] text-text-muted opacity-40">
          <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
        </p>
      </div>
    </div>
  );
}
