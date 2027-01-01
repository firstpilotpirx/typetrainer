/** Invented numbers for the mock of the three views and the review. */
export type State = "Learned" | "Better" | "Same" | "Worse" | "New";
export interface WeakSpot {
  readonly name: string;
  readonly then: number;
  readonly now: number;
  readonly state: State;
}
export interface WeakKind {
  readonly id: string;
  readonly label: string;
  readonly column: string;
  readonly one: string;
  readonly learned: number;
  readonly fresh: number;
  readonly line: readonly number[];
  readonly spots: readonly WeakSpot[];
}

const spots = (text: string): WeakSpot[] =>
  text.split(" ").map((entry) => {
    const [name = "", then, now, state] = entry.split(":");
    return { name, then: Number(then), now: Number(now), state: state as State };
  });

export const kinds: readonly WeakKind[] = [
  {
    id: "letters", label: "Letters", column: "Letter", one: "letters", learned: 4, fresh: 1,
    line: [9, 9, 10, 9, 9, 8, 8, 9, 8, 7, 7, 7, 6, 6, 6],
    spots: spots("b:82:88:Better q:90:88:Worse z:87:90:Better p:86:92:Better x:93:93:Same v:94:93:New r:88:99:Learned y:90:98:Learned u:91:99:Learned c:93:98:Learned"),
  },
  {
    id: "combinations", label: "Combinations", column: "Letters", one: "combinations", learned: 11, fresh: 3,
    line: [31, 31, 30, 31, 29, 28, 28, 27, 27, 26, 25, 25, 24, 23, 23],
    spots: spots("br:76:81:Better ough:80:82:Better pr:85:84:Worse ou:88:88:Same ight:93:90:New tion:84:91:Better cr:87:92:Better th:84:98:Learned ing:88:99:Learned st:92:100:Learned"),
  },
  {
    id: "words", label: "Words", column: "Word", one: "words", learned: 7, fresh: 2,
    line: [18, 18, 17, 18, 17, 16, 16, 15, 15, 15, 14, 14, 14, 13, 13],
    spots: spots("through:60:71:Better brought:75:75:Same another:70:80:Better problem:86:82:Worse would:90:83:New country:80:88:Better probably:67:90:Better people:80:100:Learned change:88:100:Learned house:75:98:Learned"),
  },
];

export const days = Array.from({ length: 15 }, (_, at) => `Jun ${String(at * 2 + 1)}`);

/** A line from the share then to the share now. */
export function shares(spot: WeakSpot) {
  const waves = [0, 1, -1, 0, 1, -2, 1, 0, 2, -1, 0, 1, -1, 1, 0];
  return days.map((name, at) => ({
    name,
    value: Math.min(100, Math.round(spot.then + ((spot.now - spot.then) * at) / (days.length - 1) + (waves[at] ?? 0))),
  }));
}

export interface TestRow {
  readonly at: string;
  readonly length: string;
  readonly speed: number;
  readonly accuracy: number;
  readonly mistakes: number;
  readonly left: number;
}
export const tests: readonly TestRow[] = [
  { at: "Jun 30, 18:10", length: "1 min", speed: 49, accuracy: 95, mistakes: 6, left: 1 },
  { at: "Jun 30, 18:07", length: "1 min", speed: 47, accuracy: 93, mistakes: 11, left: 2 },
  { at: "Jun 30, 09:12", length: "3 min", speed: 48, accuracy: 96, mistakes: 19, left: 0 },
  { at: "Jun 29, 20:31", length: "1 min", speed: 51, accuracy: 97, mistakes: 5, left: 0 },
  { at: "Jun 29, 20:29", length: "1 min", speed: 46, accuracy: 92, mistakes: 13, left: 4 },
  { at: "Jun 28, 08:55", length: "5 min", speed: 45, accuracy: 94, mistakes: 41, left: 3 },
  { at: "Jun 28, 08:49", length: "1 min", speed: 48, accuracy: 95, mistakes: 8, left: 1 },
  { at: "Jun 27, 19:02", length: "30 s", speed: 52, accuracy: 98, mistakes: 2, left: 0 },
];

/** `[x]` a corrected letter, `{x}` one left wrong; written as a word with the place of that letter. */
export const text =
  "people go through[3] the old house and bring water for another[2] long day while the problem[3] of the country[1] would change after every small step{2} they make together[1] near the river".replace(
    /(\w+)([[{])(\d)([\]}])/g,
    (_, word: string, open: string, at: string, close: string) =>
      word.slice(0, Number(at)) + open + word.charAt(Number(at)) + close + word.slice(Number(at) + 1),
  );

export interface Mistake {
  readonly word: string;
  readonly at: number;
  readonly typed: string;
  readonly erased: number;
  readonly fixed: boolean;
}
export const mistakes: readonly Mistake[] = [
  { word: "through", at: 3, typed: "p", erased: 1, fixed: true },
  { word: "another", at: 2, typed: "i", erased: 3, fixed: true },
  { word: "problem", at: 3, typed: "v", erased: 1, fixed: true },
  { word: "country", at: 1, typed: "u", erased: 2, fixed: true },
  { word: "step", at: 2, typed: "r", erased: 0, fixed: false },
  { word: "together", at: 1, typed: "i", erased: 1, fixed: true },
];
