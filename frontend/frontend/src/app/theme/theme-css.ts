import { component } from "./component";
import { type PrimitiveName, primitive } from "./primitive";
import { semantic } from "./semantic";

const valueOf = (name: PrimitiveName) => primitive.get(name) ?? name;

/** The tokens as the Tailwind theme; Tailwind's own colours, fonts and looks are switched off. */
export function themeCss(): string {
  const colors = Object.entries(semantic).map(
    ([name, { light, dark }]) => `  --color-${name}: light-dark(${valueOf(light)}, ${valueOf(dark)});`,
  );
  const parts = Object.entries(component).map(([name, value]) => `  --${name}: ${value};`);
  const off = ["color", "font", "text", "font-weight", "radius", "shadow"].map((group) => `  --${group}-*: initial;`);
  return [
    "/* Generated from the tokens beside this file: pnpm run theme */",
    "@theme {",
    ...off,
    ...colors,
    ...parts,
    "}",
    "",
  ].join("\n");
}
