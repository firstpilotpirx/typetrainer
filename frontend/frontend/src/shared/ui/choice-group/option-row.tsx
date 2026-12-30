import { ChoiceGroup } from "./choice-group";
import { ChoiceOption } from "./choice-option";

interface OptionRowProps<Id extends string> {
  /** What is chosen, for a screen reader; no other row on the screen has the same. */
  readonly label: string;
  /** The id and the name of each option. */
  readonly options: readonly (readonly [Id, string])[];
  readonly chosen: string;
  readonly onChoose: (id: Id) => void;
}

/** One choice of a few named options. */
export function OptionRow<Id extends string>({ label, options, chosen, onChoose }: OptionRowProps<Id>) {
  return (
    <ChoiceGroup label={label}>
      {options.map(([id, name]) => (
        <ChoiceOption
          key={id}
          group={label}
          look="tall"
          label={name}
          checked={id === chosen}
          onChange={() => {
            onChoose(id);
          }}
        />
      ))}
    </ChoiceGroup>
  );
}
