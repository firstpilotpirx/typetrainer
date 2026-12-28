// R-167: the kit's own ESLint rules for a browser app: index-only, no-network, token-only
// Fits: typescript
//
// Copy to `eslint/kit-plugin.js` and enable it in `eslint.config.js` (tech-matrix-typescript.md § Lint configuration):
//
//   import kit from "./eslint/kit-plugin.js";
//   { files: ["src/**/*.{ts,tsx}"], plugins: { kit }, rules: {
//       "kit/index-only": ["error", { aliases: { "@/": "src/" } }],
//       "kit/no-network": ["error", { dataLayer: "src/data/" }],
//       "kit/token-only": "error" } }
//
// The same rules as the kit's own web workspace (web/gate/rules/, web/.dependency-cruiser.cjs `index-only`).

import fs from "node:fs";
import path from "node:path";

/** The calls that reach the network: a component gets its data through props instead. */
const networkCalls = new Set(["fetch"]);
/** The classes that open a connection or a stream. */
const networkClasses = new Set(["EventSource", "WebSocket", "XMLHttpRequest"]);
/** The browser's global stores: a component keeps no state outside its framework. */
const stores = new Set(["localStorage", "sessionStorage", "indexedDB"]);
/** The objects a global may be reached through, as in `window.fetch`. */
const globalObjects = new Set(["window", "globalThis", "self"]);

/** The global name an expression reaches: `fetch`, `window.fetch` or `globalThis.localStorage`; none for any other. */
function globalName(node) {
  if (node.type === "Identifier") return node.name;
  const { object, property } = node;
  if (
    node.type === "MemberExpression" &&
    node.computed !== true &&
    object?.type === "Identifier" &&
    globalObjects.has(object.name) &&
    property?.type === "Identifier"
  ) {
    return property.name;
  }
  return undefined;
}

/** True when the name is a local binding (a parameter, an import or a variable), not the browser's global. */
function isLocal(context, node, name) {
  let scope = context.sourceCode.getScope(node);
  while (scope !== null) {
    const variable = scope.set.get(name);
    if (variable !== undefined && variable.defs.length > 0) return true;
    scope = scope.upper;
  }
  return false;
}

/** `kit/no-network`: a component fetches nothing, opens no stream or socket and reads no browser store. */
const noNetwork = {
  meta: {
    type: "problem",
    docs: { description: "Network calls, event streams and browser stores only in the app's data layer" },
    messages: {
      network: "Network call in a component: {{name}}. Move it into {{where}} and pass the data in through props.",
      store: "Browser store in a component: {{name}}. Move it into {{where}} and pass the value in through props.",
    },
    schema: [{ type: "object", properties: { dataLayer: { type: "string" } }, additionalProperties: false }],
  },
  create(context) {
    const where = context.options[0]?.dataLayer ?? "the data layer";
    const report = (node, name, messageId) => {
      if (!isLocal(context, node, name)) context.report({ node, messageId, data: { name, where } });
    };
    return {
      CallExpression(node) {
        const name = globalName(node.callee);
        if (name !== undefined && networkCalls.has(name)) report(node, name, "network");
      },
      NewExpression(node) {
        const name = globalName(node.callee);
        if (name !== undefined && networkClasses.has(name)) report(node, name, "network");
      },
      Identifier(node) {
        if (!stores.has(node.name)) return;
        const parent = node.parent;
        // A property name (`x.localStorage`, `{ localStorage: … }`) is not the global.
        if (parent.type === "MemberExpression" && parent.property === node && globalName(parent) === undefined) return;
        if (parent.type === "Property" && parent.key === node && !parent.shorthand) return;
        report(node, node.name, "store");
      },
    };
  },
};

/** A literal that is itself a look value: a colour or a pixel size; every such value comes from a token. */
const literalLook = [
  ["colour", /#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|oklch)\([^)]{0,40}\)?/u],
  ["size", /\b\d{1,4}(?:px|\.\d{1,3}px)\b/u],
];
/** An attribute or style key whose value is the look itself, by what it sets. */
const lookKeys = new Map([
  ["strokeDasharray", "dash pattern"],
  ["rx", "radius"],
  ["ry", "radius"],
  ["borderRadius", "radius"],
  ["fontSize", "font size"],
  ["fontFamily", "font"],
]);
/** A value that names a token variable, such as `var(--text-small)`. */
const tokenValue = /^var\(--/u;

function hardCoded(text) {
  for (const [what, pattern] of literalLook) {
    const found = pattern.exec(text);
    if (found !== null) return [what, found[0]];
  }
  return undefined;
}

function literalOf(value) {
  if (value === null || value === undefined) return undefined;
  if (value.type === "Literal") return value;
  if (value.type === "JSXExpressionContainer") return literalOf(value.expression);
  return undefined;
}

function keyName(key) {
  if (key === undefined) return "";
  if (typeof key.name === "string") return key.name;
  return typeof key.value === "string" ? key.value : "";
}

/** `kit/token-only`: a component holds no literal colour, pixel size, dash pattern, radius or font. */
const tokenOnly = {
  meta: {
    type: "problem",
    docs: { description: "Components take every colour, size, dash, radius and font from the tokens" },
    messages: {
      literal: "Literal {{what}} {{value}}: use a token class or a token value.",
      look: "Literal {{what}} {{value}} in {{key}}: take it from a token.",
    },
    schema: [],
  },
  create(context) {
    const reportText = (node, text) => {
      const found = hardCoded(text);
      if (found !== undefined) context.report({ node, messageId: "literal", data: { what: found[0], value: found[1] } });
    };
    const reportKey = (node, key, value) => {
      const what = lookKeys.get(key);
      const literal = literalOf(value);
      if (what === undefined || literal === undefined) return;
      if (tokenValue.test(String(literal.value))) return;
      context.report({ node, messageId: "look", data: { what, value: JSON.stringify(literal.value), key } });
    };
    return {
      Literal(node) {
        if (typeof node.value === "string") reportText(node, node.value);
      },
      TemplateElement(node) {
        reportText(node, node.value.raw);
      },
      JSXAttribute(node) {
        reportKey(node, keyName(node.name), node.value);
      },
      Property(node) {
        if (!node.computed) reportKey(node, keyName(node.key), node.value);
      },
    };
  },
};

/** The file or folder an import names, or none for a package import. */
function target(context, source, aliases) {
  if (source.startsWith(".")) return path.resolve(path.dirname(context.filename), source);
  const alias = Object.keys(aliases).find((prefix) => source.startsWith(prefix));
  if (alias === undefined) return undefined;
  return path.resolve(context.cwd, aliases[alias], source.slice(alias.length));
}

/**
 * `kit/index-only`: a module reaches another folder only through its index: `../button`, never
 * `../button/button-view`. A file of the importer's own folder (`./button-view`) and an explicit `index` pass.
 */
const indexOnly = {
  meta: {
    type: "problem",
    docs: { description: "A folder is reached only through its index" },
    messages: {
      deep: "Import {{source}} reaches past the index of its folder: import {{folder}} and export what you need from its index.",
    },
    schema: [
      {
        type: "object",
        properties: { aliases: { type: "object", additionalProperties: { type: "string" } } },
        additionalProperties: false,
      },
    ],
  },
  create(context) {
    const aliases = context.options[0]?.aliases ?? { "@/": "src/" };
    const check = (node, source) => {
      if (typeof source !== "string") return;
      const file = target(context, source, aliases);
      if (file === undefined || isFolder(file)) return;
      if (path.dirname(file) === path.dirname(context.filename)) return;
      if (path.basename(file).replace(/\.[cm]?[jt]sx?$/u, "") === "index") return;
      context.report({ node, messageId: "deep", data: { source, folder: path.posix.dirname(source) } });
    };
    return {
      ImportDeclaration(node) {
        check(node, node.source.value);
      },
      ExportNamedDeclaration(node) {
        if (node.source) check(node, node.source.value);
      },
      ExportAllDeclaration(node) {
        check(node, node.source.value);
      },
      ImportExpression(node) {
        if (node.source.type === "Literal") check(node, node.source.value);
      },
    };
  },
};

function isFolder(file) {
  try {
    return fs.statSync(file).isDirectory();
  } catch {
    return false;
  }
}

/** The kit's own lint rules, as the plugin `kit`. */
const kit = {
  meta: { name: "kit" },
  rules: { "index-only": indexOnly, "no-network": noNetwork, "token-only": tokenOnly },
};

export default kit;
