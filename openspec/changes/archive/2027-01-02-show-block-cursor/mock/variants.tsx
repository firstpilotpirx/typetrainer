const options = [
  { name: "Now", hint: "thin line", look: "relative -ml-0.5 border-l-2 border-accent text-text-muted", frame: "border-danger" },
  { name: "1", hint: "soft block", look: "relative rounded-[4px] bg-accent-soft text-accent shadow-[inset_0_-3px_0_var(--color-accent)]", frame: "border-success" },
  { name: "2", hint: "solid block", look: "relative rounded-[4px] bg-accent text-on-accent", frame: "border-success" },
  { name: "3", hint: "thick line below", look: "relative text-text shadow-[inset_0_-4px_0_var(--color-accent)]", frame: "border-success" },
];
const TEXT = "whistles forward escape seem monthly heads↵";
// On the space after "seem"; on the letter after a wrong one.
const samples = [
  { cursor: 28, wrong: -1, typed: "" },
  { cursor: 31, wrong: 30, typed: "i" },
];

function Line({ sample, look }: { readonly sample: (typeof samples)[number]; readonly look: string }) {
  const { cursor, wrong, typed } = sample;
  return (
    <div>
      {Array.from(TEXT, (letter, at) => {
        const own =
          at === cursor ? look
          : at === wrong ? "relative rounded-[4px] bg-danger-soft text-danger"
          : at === 3 ? "text-text underline decoration-warning decoration-2 underline-offset-8"
          : at < cursor ? "text-text" : "text-text-muted";
        return (
          <span key={at} className={`${own} ${letter === "↵" ? "text-[24px]" : ""}`}>
            {letter}
            {at === wrong && <span className="absolute inset-x-0 top-full text-center text-[18px] leading-[20px] text-danger">{typed}</span>}
          </span>
        );
      })}
    </div>
  );
}

/** Ways to show where the next letter goes, on the user's own text. */
export default function Cursors() {
  return (
    <div className="flex flex-col gap-4 bg-background p-6 text-text">
      {options.map(({ name, hint, look, frame }) => (
        <section key={name} className={`rounded-[12px] border-2 px-6 py-4 ${frame}`}>
          <h2 className="text-[20px] font-semibold">
            {name} <span className="font-normal text-text-muted">{hint}</span>
          </h2>
          <div className="font-code text-[32px] leading-[64px] whitespace-pre">
            {samples.map((sample) => (
              <Line key={sample.cursor} sample={sample} look={look} />
            ))}
          </div>
        </section>
      ))}
    </div>
  );
}
