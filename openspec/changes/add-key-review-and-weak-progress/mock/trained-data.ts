// Invented data of the mock.
export interface Spot {
  readonly name: string;
  readonly right: number;
}

export const mistakes: Readonly<Record<string, readonly Spot[]>> = {
  Letters: [
    { name: "b", right: 87 },
    { name: "r", right: 89 },
  ],
  Combinations: [
    { name: "ob", right: 78 },
    { name: "ght", right: 84 },
  ],
  Words: [
    { name: "probably", right: 71 },
    { name: "through", right: 80 },
  ],
  Numbers: [{ name: "7", right: 88 }],
  Symbols: [{ name: "{", right: 82 }],
};

export const steps = ["Keys", "Combinations", "Words", "Mixed"];

export interface Trained {
  readonly name: string;
  readonly from: number;
  readonly to: number;
  readonly step: number;
}

export const trained: readonly Trained[] = [
  { name: "b", from: 84, to: 97, step: 4 },
  { name: "ob", from: 76, to: 96, step: 4 },
  { name: "probably", from: 70, to: 98, step: 4 },
  { name: "r", from: 88, to: 97, step: 4 },
  { name: "ght", from: 80, to: 92, step: 3 },
  { name: "through", from: 79, to: 91, step: 2 },
];

const speeds = [34, 36, 33, 38, 41, 39, 42, 40, 44, 43, 46, 45];
export const speedOfPractice = speeds.map((speed, at) => ({ name: `${String((at + 1) * 25)} s`, speed }));
