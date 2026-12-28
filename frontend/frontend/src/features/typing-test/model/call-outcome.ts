/** What became of a call to the trainer. */
export type CallOutcome<Value> =
  | { readonly kind: "done"; readonly value: Value }
  /** Nobody answered. */
  | { readonly kind: "silent" }
  /** The trainer refused; `again` when the same call may work later. */
  | { readonly kind: "refused"; readonly message: string; readonly again: boolean };
