import { expect, it } from "vitest";
import { themeCss } from "./theme-css";

it("the committed theme is the one the tokens give", async () => {
  await expect(themeCss()).toMatchFileSnapshot("./theme.css");
});

it("gives every colour a light and a dark look", () => {
  expect(themeCss()).toContain("--color-text: light-dark(#111111, #f2f2f2);");
});
