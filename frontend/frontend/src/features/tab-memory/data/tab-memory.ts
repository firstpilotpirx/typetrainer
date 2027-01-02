/** Keeps a text for the next page of this tab; a browser that keeps nothing is no trouble. */
export function keepText(name: string, text: string): void {
  try {
    sessionStorage.setItem(name, text);
  } catch {
    // The next page opens as a new one.
  }
}

/** Takes the kept text out of the memory of the tab. */
export function takeText(name: string): string | undefined {
  try {
    const text = sessionStorage.getItem(name);
    sessionStorage.removeItem(name);
    return text ?? undefined;
  } catch {
    return undefined;
  }
}
