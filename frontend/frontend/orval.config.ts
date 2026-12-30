import { defineConfig } from "orval";

export default defineConfig({
  api: {
    input: "../../api/openapi.yaml",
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
