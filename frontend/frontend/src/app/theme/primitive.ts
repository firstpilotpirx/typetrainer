const colors = {
  white: "#ffffff",
  gray50: "#fafafa",
  gray150: "#f0f0f0",
  gray200: "#e5e5e5",
  gray400: "#a1a1a1",
  gray600: "#666666",
  gray800: "#2e2e2e",
  gray825: "#242424",
  gray850: "#1a1a1a",
  gray900: "#111111",
  gray950: "#0a0a0a",
  gray100: "#f2f2f2",
  blue50: "#f5f9ff",
  blue400: "#3d8bff",
  blue500: "#0066ff",
  blue950: "#001a40",
  red100: "#ffe5e7",
  red400: "#ff4d58",
  red500: "#ff1f2d",
  red950: "#3d0a0f",
  green400: "#30d158",
  green500: "#00b341",
  orange50: "#fff4e5",
  orange400: "#ffa31a",
  orange500: "#ff9500",
  orange950: "#3a2200",
  shade6: "rgb(0 0 0 / 6%)",
  shade35: "rgb(0 0 0 / 35%)",
  shade40: "rgb(0 0 0 / 40%)",
} as const;

export type PrimitiveName = keyof typeof colors;

/** Every colour of the page, by what it looks like. */
export const primitive: ReadonlyMap<string, string> = new Map(Object.entries(colors));
