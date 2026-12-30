/** Invented numbers for the statistics mock. */
export type Measure = "speed" | "accuracy" | "consistency";
export type Period = "day" | "week" | "month" | "year" | "all";
export interface Spot {
  readonly name: string;
  readonly accuracy: number;
  readonly speed: number;
}
export interface Totals {
  readonly speed: number;
  readonly accuracy: number;
  readonly consistency: number;
}

const spots = (text: string): Spot[] =>
  text.split(" ").map((entry) => {
    const [name = "", accuracy, speed] = entry.split(":");
    return { name, accuracy: Number(accuracy), speed: Number(speed) };
  });

export const letters = spots(
  "b:86:31 r:88:35 p:89:36 y:90:33 q:90:24 u:91:39 z:91:25 x:92:28 v:93:37 c:93:40 m:94:42 w:94:41 g:95:43 k:95:45 f:96:46 j:96:38 l:96:48 h:97:50 d:97:51 i:97:52 n:98:53 o:98:54 s:98:52 a:98:55 t:99:57 e:99:59",
);
export const combinations = spots(
  "br:81:27 ough:82:28 th:84:34 pr:86:30 ing:88:36 ou:88:35 tion:89:33 ight:90:35 cr:91:34 ment:92:38 ch:93:41 st:94:44 er:96:50 the:97:55 in:98:56 an:98:57",
);
export const words = spots(
  "through:71:25 brought:75:26 another:78:31 would:80:33 problem:82:29 probably:84:27 country:86:32 people:88:38 change:91:42 water:93:46 house:95:48 long:97:54 their:97:55 after:98:56",
);

export const periods: Record<Period, { readonly names: readonly string[]; readonly tests: number; readonly practice: number; readonly before: string }> = {
  day: { names: ["09:10", "09:12", "09:15", "13:40", "13:42", "18:05", "18:07", "18:10"], tests: 8, practice: 5, before: "yesterday" },
  week: { names: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], tests: 41, practice: 22, before: "last week" },
  month: { names: Array.from({ length: 15 }, (_, at) => `Jun ${String(at * 2 + 1)}`), tests: 168, practice: 90, before: "last month" },
  year: { names: ["Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan", "Feb", "Mar", "Apr", "May", "Jun"], tests: 1240, practice: 610, before: "last year" },
  all: { names: ["2024 Q3", "2024 Q4", "2025 Q1", "2025 Q2", "2025 Q3", "2025 Q4", "2026 Q1", "2026 Q2"], tests: 2105, practice: 930, before: "" },
};

export const totals: Record<Period, Totals & { readonly change: Totals }> = {
  day: { speed: 49, accuracy: 95, consistency: 75, change: { speed: 1, accuracy: -1, consistency: 2 } },
  week: { speed: 48, accuracy: 95, consistency: 74, change: { speed: 2, accuracy: 1, consistency: 1 } },
  month: { speed: 47, accuracy: 94, consistency: 72, change: { speed: 4, accuracy: 1, consistency: 3 } },
  year: { speed: 41, accuracy: 93, consistency: 68, change: { speed: 9, accuracy: 3, consistency: 6 } },
  all: { speed: 38, accuracy: 92, consistency: 66, change: { speed: 0, accuracy: 0, consistency: 0 } },
};

const waves = [-0.9, -0.2, -0.7, 0.1, -0.4, 0.5, -0.1, 0.3, 0.9, 0.2, 0.7, 0.4, 1, 0.6, 1.1];

/** A line that ends a little over `value`. */
export function progress(names: readonly string[], value: number, spread: number) {
  return names.map((name, at) => {
    const rise = (at / Math.max(1, names.length - 1) - 0.6) * spread;
    return { name, value: Math.min(100, Math.round(value + rise + (waves[at] ?? 0) * spread * 0.3)) };
  });
}
