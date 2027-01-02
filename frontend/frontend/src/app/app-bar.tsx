interface Place<Id extends string> {
  readonly id: Id;
  readonly label: string;
}

interface AppBarProps<Id extends string> {
  readonly places: readonly Place<Id>[];
  /** The id of the open place. */
  readonly current: Id;
  readonly onOpen?: (id: Id) => void;
}

function lookOf(isCurrent: boolean): string {
  return isCurrent ? "bg-accent-soft text-accent" : "text-text-muted hover:bg-surface-hover";
}

/** The name of the program and its places. */
export function AppBar<Id extends string>({ places, current, onOpen }: AppBarProps<Id>) {
  return (
    <header className="flex flex-wrap items-center gap-4 border-b border-border bg-surface px-4 py-2">
      <span className="text-large font-semibold">typetrainer</span>
      <nav aria-label="Places">
        <ul className="flex gap-1">
          {places.map(({ id, label }) => (
            <li key={id}>
              <button
                type="button"
                aria-current={id === current ? "page" : undefined}
                className={`block cursor-pointer rounded-pill px-3 py-1 font-medium ${lookOf(id === current)}`}
                onClick={() => {
                  onOpen?.(id);
                }}
              >
                {label}
              </button>
            </li>
          ))}
        </ul>
      </nav>
    </header>
  );
}
