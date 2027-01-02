export type State = "new" | "passed" | "repeat" | 1 | 2 | 3 | 4;
export interface Lesson {
  readonly name: string;
  readonly state: State;
}
export interface Part {
  readonly title: string;
  readonly lessons: readonly Lesson[];
}

const known = new Map<string, State>([
  ["f", "passed"], ["j", "passed"], ["d", "repeat"], ["k", "passed"], ["s", "passed"], ["a", 3], ["e", "passed"],
  ["in", "passed"], ["er", "passed"], ["es", 2],
]);
const part = (title: string, names: readonly string[], mixes: readonly string[] = ["mix"]): Part => ({
  title,
  lessons: [...names.map((name) => ({ name, state: known.get(name) ?? "new" })), ...mixes.map((name) => ({ name, state: "new" as const }))],
});

export const letters: readonly Part[] = [
  part("Home row", Array.from("fjdksalgh")),
  part("Top row", Array.from("rueiwotyqp")),
  part("Bottom row", Array.from("vmcnbxz")),
  part("Together", [], ["left hand", "right hand", "all letters"]),
];
export const combinations: readonly Part[] = [
  part("2 letters", ["in", "er", "es", "re", "ed", "te", "ti", "on", "at", "en", "ng", "st"]),
  part("3 letters", ["ing", "ion", "ive", "ate", "ent", "ter", "ers", "ess", "ted", "con", "pro", "est"]),
  part("4 letters", ["tion", "ting", "atio", "able", "ions", "with", "ated", "ring", "ence", "ight", "cont", "ally"]),
  part("5 letters", ["ation", "tions", "ating", "ction", "ement", "ments", "ition", "ology", "ional", "ously", "press", "ility"]),
];
export const courses = [
  { name: "Letters", done: 6, of: 32 },
  { name: "Combinations", done: 2, of: 52 },
  { name: "Words", done: 0, of: 3 },
  { name: "Numbers", done: 0, of: 13 },
  { name: "Symbols", done: 0, of: 36 },
] as const;
