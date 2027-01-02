import { defineConfig } from "orval";

/** The page reads no description, and each one would stay in its script. */
const withoutTexts = <T extends object>(api: T): T => {
  const copy = structuredClone(api);
  JSON.stringify(copy, function (this: Record<string, unknown>, key, value: unknown) {
    if (key === "description" && typeof value === "string") delete this["description"];
    return value;
  });
  return copy;
};

export default defineConfig({
  api: {
    input: { target: "../../api/openapi.yaml", override: { transformer: withoutTexts } },
    output: {
      client: "zod",
      mode: "single",
      target: "src/shared/api/schemas.ts",
      override: {
        zod: {
          version: 4,
          variant: "mini",
          unsupported: "error",
          generateReusableSchemas: true,
          generateCompanionTypes: true,
          strict: { param: true, query: true, header: true, body: true, response: true },
        },
      },
    },
  },
});
