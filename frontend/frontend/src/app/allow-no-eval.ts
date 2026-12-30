import { config } from "zod/mini";

// WHY: the page may not make code from text (Content-Security-Policy); Zod reads this while the schemas are made.
config({ jitless: true });
