// Invented data of the mock.
export interface Spot {
  readonly name: string;
  readonly right: number;
  readonly delay: number;
}

export const weak: Readonly<Record<string, readonly Spot[]>> = {
  Letters: [
    { name: "r", right: 86, delay: 340 },
    { name: "b", right: 88, delay: 390 },
    { name: "u", right: 91, delay: 310 },
  ],
  Combinations: [
    { name: "th", right: 84, delay: 420 },
    { name: "ou", right: 87, delay: 380 },
    { name: "ing", right: 89, delay: 460 },
  ],
  Words: [
    { name: "through", right: 71, delay: 510 },
    { name: "another", right: 78, delay: 450 },
    { name: "would", right: 80, delay: 430 },
  ],
  "Numbers and symbols": [
    { name: "{", right: 74, delay: 620 },
    { name: "7", right: 82, delay: 540 },
    { name: "@", right: 85, delay: 580 },
  ],
};

export const confusions = [
  { expected: "e", typed: "i", times: 6 },
  { expected: "r", typed: "s", times: 4 },
  { expected: "b", typed: "v", times: 3 },
  { expected: "{", typed: "[", times: 2 },
] as const;

const speeds = [48, 47, 45, 46, 41, 38, 42, 44, 43, 36, 40, 43];
export const speedOfTest = speeds.map((speed, at) => ({ name: `${String((at + 1) * 5)} s`, speed }));
