interface ItemChoiceProps {
  readonly items: readonly string[];
  readonly chosen: readonly string[];
  readonly onToggle: (item: string) => void;
}

function lookOf(isChosen: boolean): string {
  return isChosen ? "border-accent bg-accent-soft text-accent" : "border-border bg-surface hover:bg-surface-hover";
}

/** The single letters, combinations, digits or symbols of a group. */
export function ItemChoice({ items, chosen, onToggle }: ItemChoiceProps) {
  return (
    <div role="group" aria-label="Single ones" className="grid grid-cols-5 gap-2 sm:grid-cols-10">
      {items.map((item) => (
        <button
          key={item}
          type="button"
          aria-pressed={chosen.includes(item)}
          className={`cursor-pointer rounded-tile border py-1.25 font-tile text-large lg:text-tile ${lookOf(chosen.includes(item))}`}
          onClick={() => {
            onToggle(item);
          }}
        >
          {item}
        </button>
      ))}
    </div>
  );
}
