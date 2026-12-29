const SHORT_SECONDS = 60;
const LONG_SECONDS = 120;

/** How long a test can last, in seconds; the first one is the usual length. */
export const TEST_LENGTHS = [SHORT_SECONDS, LONG_SECONDS] as const;

export type TestSeconds = (typeof TEST_LENGTHS)[number];
