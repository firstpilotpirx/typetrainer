// Invented data of the mock.
export const text =
  "their house would never change after three other people learned the story because every small letter still matters when the water runs under the bridge and another morning starts with light over the open field where children play until night while someone reads a good paper near the river and thinks about work";

export const practiceText =
  "other three number would there river north should water their paper order through early world thing right could letter another";

export interface Spot {
  readonly name: string;
  readonly right: number;
  readonly delay: number;
}

export const weak = {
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
} as const satisfies Record<string, readonly Spot[]>;

export const confusions = [
  { expected: "e", typed: "i", times: 6 },
  { expected: "r", typed: "s", times: 4 },
  { expected: "b", typed: "v", times: 3 },
  { expected: "u", typed: "y", times: 2 },
] as const;

const speeds = [48, 47, 45, 46, 41, 38, 42, 44, 43, 36, 40, 43];
export const speedOfTest = speeds.map((speed, at) => ({ name: `${String((at + 1) * 5)} s`, speed }));

export const choices = {
  letters: "etaoinshrdlucmfwypvbgkjqxz".split(""),
  two: ["th", "he", "in", "er", "an", "re", "on", "at", "en", "nd", "ou", "ea", "st", "ti", "es", "or", "te", "of"],
  three: ["the", "and", "ing", "her", "ere", "ent", "tha", "nth", "was", "eth", "for", "ion"],
  four: ["that", "ther", "with", "tion", "here", "ould", "ight", "have", "hich", "ever"],
} as const;

export const accuracyOf = (name: string): number => {
  const known: Readonly<Record<string, number>> = { r: 86, b: 88, u: 91, th: 84, ou: 87, ing: 89, ould: 85 };
  return known[name] ?? 95 + (name.charCodeAt(0) % 5);
};

export const progress = {
  Day: [
    ["Mon", 38, 92],
    ["Tue", 39, 93],
    ["Wed", 39, 92],
    ["Thu", 41, 94],
    ["Fri", 40, 95],
    ["Sat", 42, 95],
    ["Sun", 43, 96],
  ],
  Week: [
    ["1 Sep", 33, 89],
    ["8 Sep", 35, 90],
    ["15 Sep", 36, 92],
    ["22 Sep", 38, 92],
    ["29 Sep", 40, 94],
    ["6 Oct", 42, 95],
  ],
  Month: [
    ["May", 27, 86],
    ["Jun", 30, 88],
    ["Jul", 32, 90],
    ["Aug", 34, 91],
    ["Sep", 37, 92],
    ["Oct", 42, 95],
  ],
} as const;

export const letterProgress = [
  { name: "r", before: 79, now: 86, trend: [79, 80, 82, 81, 84, 86] },
  { name: "th", before: 80, now: 84, trend: [80, 79, 81, 83, 82, 84] },
  { name: "b", before: 85, now: 88, trend: [85, 86, 85, 87, 88, 88] },
  { name: "ou", before: 88, now: 87, trend: [88, 89, 88, 87, 88, 87] },
  { name: "u", before: 87, now: 91, trend: [87, 88, 88, 90, 90, 91] },
];
