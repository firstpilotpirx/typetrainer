// R-180, R-177: a browser app is app → features → shared, and a feature is reached only through its index.
// Fits: typescript
// Copy to `.dependency-cruiser.cjs` beside the package.json of the browser app. `check-module-links.sh`
// runs it and words each broken link; `depcruise --config .dependency-cruiser.cjs src` runs it alone.
//
//   src/app/               starts the program, joins the features
//   src/features/<name>/   index.ts, components/, model/, data/
//   src/shared/            ui and tools for two or more features; api/ holds the schemas and the one HTTP client
//
// The HTTP client is the file or folder of src/shared/api/ with `client` in its name: model/ may use the schemas, never it.
// Test files are not judged.
const FEATURE = "^src/features/([^/]+)/";
const rule = (name, comment, from, to) => ({ name, comment, severity: "error", from, to });

module.exports = {
  forbidden: [
    rule("no-cycle", "two files never import each other, directly or through others", {}, { circular: true }),
    rule(
      "app-features-shared",
      "imports point downwards: no feature and no shared part knows the app part",
      { path: "^src/(features|shared)/" },
      { path: "^src/(app/|[^/]+$)" },
    ),
    rule(
      "feature-index-only",
      "the app part reaches a feature only through its index",
      { path: "^src/", pathNot: "^src/(features|shared)/" },
      { path: FEATURE, pathNot: "^src/features/[^/]+/index[.]ts$" },
    ),
    rule(
      "feature-knows-no-feature",
      "features never import each other; the app part joins them",
      { path: FEATURE },
      { path: FEATURE, pathNot: "^src/features/$1/" },
    ),
    rule(
      "feature-parts",
      "a feature holds its index, components/, model/ and data/ only",
      {},
      { path: FEATURE, pathNot: "^src/features/[^/]+/(index[.]ts$|(components|model|data)/)" },
    ),
    rule(
      "model-is-pure",
      "model/ is screen logic in plain TypeScript: no React, no component, no request",
      { path: "^src/features/[^/]+/model/" },
      {
        path: [
          "^src/features/[^/]+/(components|data)/",
          "[.]tsx$",
          "^src/shared/api/.*client",
          "(^|node_modules/)(react|react-dom|axios|ky|swr|@tanstack/react-query)(/|$)",
        ],
      },
    ),
    rule(
      "shared-knows-no-feature",
      "shared code knows no feature",
      { path: "^src/shared/" },
      { path: FEATURE },
    ),
  ],
  options: {
    doNotFollow: { path: "node_modules" },
    exclude: { path: ["[.](test|spec)[.]tsx?$", "/(tests?|__tests__)/"] },
    tsConfig: { fileName: "tsconfig.json" },
    tsPreCompilationDeps: true,
    combinedDependencies: true,
    enhancedResolveOptions: { exportsFields: ["exports"], conditionNames: ["import", "default"] },
  },
};
