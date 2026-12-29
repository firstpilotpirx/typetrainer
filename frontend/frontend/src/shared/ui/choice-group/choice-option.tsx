import type { InputHTMLAttributes } from "react";

interface ChoiceOptionProps extends Pick<InputHTMLAttributes<HTMLInputElement>, "onChange" | "onClick" | "readOnly"> {
  /** The same name for every option of one group. */
  readonly group: string;
  readonly label: string;
  readonly checked: boolean;
  /** How the chosen option stands out: above the others, also in a taller row, or only by its background. */
  readonly look: "raised" | "tall" | "flat";
}

const RAISED = "has-checked:bg-surface has-checked:shadow-option";
const FLAT = "leading-choice has-checked:bg-chosen";

/** One option of a choice group. */
export function ChoiceOption({ group, label, look, ...input }: Readonly<ChoiceOptionProps>) {
  return (
    <label
      className={`cursor-pointer rounded-control px-1 text-small font-medium whitespace-nowrap text-text-muted has-checked:text-text has-focus-visible:outline-2 has-focus-visible:outline-accent sm:px-3 ${look === "tall" ? "py-1" : "py-0.75"} ${look === "flat" ? FLAT : RAISED}`}
    >
      <input type="radio" name={group} className="sr-only" {...input} />
      {label}
    </label>
  );
}
