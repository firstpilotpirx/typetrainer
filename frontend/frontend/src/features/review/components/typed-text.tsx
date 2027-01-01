import type { MarkedRunResponse } from "../../../shared/api";
import { ENTER_SIGN } from "../../../shared/enter-sign";

const LOOKS: ReadonlyMap<MarkedRunResponse["mark"], string> = new Map([
  ["corrected", "border-b-2 text-accent"],
  ["wrong", "border-b-2 text-danger"],
]);

/** The typed text with every place that held a wrong letter marked, and what the marks mean. */
export function TypedText({ text }: { readonly text: readonly MarkedRunResponse[] }) {
  return (
    <section className="flex flex-col gap-3">
      <div
        role="group"
        aria-label="Typed text"
        className="font-code text-spot"
        style={{ lineHeight: 1.9, whiteSpace: "pre-line" }}
      >
        {text.map(({ letters, mark }, at) => (
          <span key={`${String(at)} ${letters}`} className={LOOKS.get(mark)}>
            {letters.replaceAll(ENTER_SIGN, `${ENTER_SIGN}\n`)}
          </span>
        ))}
      </div>
      <p className="flex gap-6 text-small text-text-muted">
        <span>
          <span className={LOOKS.get("corrected")}>a</span> corrected
        </span>
        <span>
          <span className={LOOKS.get("wrong")}>a</span> left wrong
        </span>
      </p>
    </section>
  );
}
