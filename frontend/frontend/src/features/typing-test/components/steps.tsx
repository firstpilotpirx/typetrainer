import { STEP_NAMES } from "../../../shared/step-name";
import type { ShownSteps } from "../model";

const SIZE = 14;

const DONE = { state: "done", mark: "border-accent bg-accent text-on-accent", label: "font-medium" } as const;
const CURRENT = { state: "current", mark: "border-accent bg-accent-soft text-accent", label: "font-medium" } as const;
const WAITING = {
  state: "waiting",
  mark: "border-border bg-surface text-text-muted",
  label: "text-text-muted",
} as const;

function lookOf(at: number, now: number) {
  if (at < now) return DONE;
  return at === now ? CURRENT : WAITING;
}

function Tick() {
  return (
    <svg width={SIZE} height={SIZE} viewBox="0 0 24 24" fill="none" stroke="currentColor" className="stroke-2">
      <path d="M20 6 9 17l-5-5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

/** The mistake of the present line and how far its steps are. */
export function Steps({ name, step }: Readonly<Pick<ShownSteps, "name" | "step">>) {
  const steps = [...STEP_NAMES];
  const now = steps.findIndex(([id]) => id === step);
  return (
    <div className="flex flex-wrap items-center gap-x-5">
      <span className="flex h-10 items-center font-code text-step font-semibold">{name}</span>
      <ol aria-label="Steps" className="flex flex-wrap items-center gap-3">
        {steps.map(([id, title], at) => {
          const { state, mark, label } = lookOf(at, now);
          return (
            <li
              key={id}
              aria-current={state === "current" ? "step" : undefined}
              className="flex items-center gap-2 text-small"
            >
              <span
                aria-hidden
                className={`flex size-6 items-center justify-center rounded-pill border font-medium ${mark}`}
              >
                {state === "done" ? <Tick /> : at + 1}
              </span>
              <span className={label}>{title}</span>
              <span className="sr-only">, {state}</span>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
