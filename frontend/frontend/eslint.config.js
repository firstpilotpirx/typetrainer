import path from "node:path";
import eslintComments from "@eslint-community/eslint-plugin-eslint-comments";
import vitest from "@vitest/eslint-plugin";
import checkFile from "eslint-plugin-check-file";
import jsxA11y from "eslint-plugin-jsx-a11y";
import react from "eslint-plugin-react";
import reactHooks from "eslint-plugin-react-hooks";
import security from "eslint-plugin-security";
import sonarjs from "eslint-plugin-sonarjs";
import tailwindcss from "eslint-plugin-tailwindcss";
import tseslint from "typescript-eslint";
import kit from "./eslint/kit-plugin.js";

const clock = "R-157: read the time through the Clock port";
const newDate = { selector: "NewExpression[callee.name='Date'][arguments.length=0]", message: clock };
const looseObject = {
  selector: "CallExpression[callee.object.name=/^z(od)?$/][callee.property.name='object']",
  message: "R-162: use z.strictObject, which refuses an unknown field",
};
const literalLook = {
  selector: "Literal[value=/#[0-9a-fA-F]{3,8}\\b|\\b(rgba?|hsla?|oklch)\\(|\\b\\d+(\\.\\d+)?px\\b/]",
  message: "R-167: take the value from a token",
};

export default tseslint.config(
  { ignores: ["dist/", "eslint/", "src/shared/api/schemas.ts", ".dependency-cruiser.cjs", "eslint.config.js"] },
  ...tseslint.configs.strictTypeChecked,
  sonarjs.configs.recommended,
  security.configs.recommended,
  {
    languageOptions: { parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname } },
    rules: {
      "max-lines-per-function": ["error", { max: 40, skipBlankLines: true, skipComments: true }],
      "max-lines": ["error", { max: 300, skipBlankLines: true, skipComments: true }],
      "max-params": ["error", 5],
      "max-depth": ["error", 4],
      "sonarjs/cognitive-complexity": ["error", 15],
      "no-magic-numbers": "off",
      "@typescript-eslint/no-magic-numbers": [
        "error",
        { ignore: [-1, 0, 1, 2], ignoreEnums: true, ignoreReadonlyClassProperties: true, ignoreTypeIndexes: true },
      ],
      "@typescript-eslint/switch-exhaustiveness-check": [
        "error",
        { considerDefaultExhaustiveForUnions: true, requireDefaultForNonUnion: true },
      ],
      "@typescript-eslint/prefer-readonly": "error",
      "@typescript-eslint/naming-convention": [
        "error",
        {
          selector: ["class", "interface", "typeAlias", "enum", "enumMember"],
          format: ["PascalCase"],
          custom: { regex: "(Manager|Store|Dao|Helper|Util|Model)$", match: false },
        },
        { selector: "interface", format: ["PascalCase"], custom: { regex: "^I[A-Z]", match: false } },
        {
          selector: ["function", "method", "parameter"],
          format: ["camelCase", "PascalCase"],
          leadingUnderscore: "allow",
        },
        { selector: "variable", format: ["camelCase", "UPPER_CASE", "PascalCase"], leadingUnderscore: "allow" },
        {
          selector: ["objectLiteralMethod", "objectLiteralProperty"],
          modifiers: ["requiresQuotes"],
          format: null,
        },
      ],
      "no-restricted-properties": [
        "error",
        { object: "Date", property: "now", message: clock },
        { object: "performance", property: "now", message: clock },
      ],
      "@typescript-eslint/consistent-type-assertions": ["error", { assertionStyle: "never" }],
      "no-restricted-syntax": ["error", newDate, looseObject],
    },
  },
  {
    files: ["src/**/*.{ts,tsx}"],
    plugins: { "check-file": checkFile },
    rules: {
      "check-file/filename-naming-convention": [
        "error",
        { "src/**/*.{ts,tsx}": "KEBAB_CASE" },
        { ignoreMiddleExtensions: true },
      ],
      "check-file/folder-naming-convention": ["error", { "src/**/": "KEBAB_CASE" }],
      "check-file/filename-blocklist": [
        "error",
        { "**/*-{manager,store,dao,helper,util,model}.{ts,tsx}": "<role-name>.ts" },
        { errorMessage: "R-047: {{ target }} ends in a banned suffix; name the role" },
      ],
    },
  },
  {
    plugins: { "eslint-comments": eslintComments },
    linterOptions: { reportUnusedDisableDirectives: "error" },
    rules: {
      "eslint-comments/require-description": ["error", { ignore: [] }],
      "eslint-comments/no-unlimited-disable": "error",
      "eslint-comments/no-unused-disable": "error",
    },
  },
  {
    files: ["src/**/*.{ts,tsx}"],
    plugins: { react, "react-hooks": reactHooks, "jsx-a11y": jsxA11y, tailwindcss },
    languageOptions: { parserOptions: { ecmaFeatures: { jsx: true } } },
    settings: {
      react: { version: "19.3" },
      tailwindcss: { cssConfigPath: path.join(import.meta.dirname, "src/app/main.css") },
    },
    rules: {
      ...react.configs.flat.recommended.rules,
      ...react.configs.flat["jsx-runtime"].rules,
      ...reactHooks.configs.recommended.rules,
      ...jsxA11y.flatConfigs.strict.rules,
      "react/prop-types": "off",
      "tailwindcss/no-arbitrary-value": "error",
      "tailwindcss/no-custom-classname": "error",
      "tailwindcss/no-contradicting-classname": "error",
      "no-restricted-syntax": ["error", literalLook, newDate, looseObject],
    },
  },
  {
    files: ["src/**/*.{ts,tsx}"],
    ignores: ["**/*.test.{ts,tsx}"],
    plugins: { kit },
    rules: {
      "kit/index-only": "error",
      "kit/no-network": ["error", { dataLayer: "the feature's data/" }],
      "kit/token-only": "error",
    },
  },
  { files: ["src/features/*/data/**", "src/shared/api/**"], rules: { "kit/no-network": "off" } },
  {
    // The tokens are the one place that holds literal looks.
    files: ["src/app/theme/**"],
    rules: { "kit/token-only": "off", "no-restricted-syntax": ["error", newDate, looseObject] },
  },
  {
    files: ["src/shared/clock/**/*.ts"],
    rules: { "no-restricted-properties": "off", "no-restricted-syntax": ["error", looseObject] },
  },
  {
    files: ["**/*.test.{ts,tsx}"],
    plugins: { vitest },
    rules: {
      "@typescript-eslint/no-magic-numbers": "off",
      "max-lines-per-function": "off",
      "vitest/expect-expect": ["error", { assertFunctionNames: ["expect", "expect*", "assert*"] }],
      "vitest/no-disabled-tests": "error",
      "vitest/no-focused-tests": "error",
    },
  },
);
