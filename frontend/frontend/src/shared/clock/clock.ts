import { localDateTime } from "./local-date-time";

/** The only way to read the time. */
export interface Clock {
  /** Milliseconds since some fixed moment; never goes back. */
  readonly elapsed: () => number;
  /** The date and time of the user with the offset of the time zone. */
  readonly dateTime: () => string;
}

/** The clock of the computer. */
export const systemClock: Clock = {
  elapsed: () => performance.now(),
  dateTime: () => {
    const now = new Date();
    return localDateTime(now, now.getTimezoneOffset());
  },
};
