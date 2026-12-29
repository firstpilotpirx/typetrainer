/**
 * A screen of that density, as the pictures were made on: an emulated one puts every edge at a whole CSS pixel. The
 * browser starts anew for it, so a file has one such screen.
 */
export const realScreen = ({ width, height }: Readonly<Record<"width" | "height", number>>, density: number) => ({
  viewport: null,
  deviceScaleFactor: async ({}, use: (factor: undefined) => Promise<void>) => use(undefined),
  launchOptions: {
    args: [`--force-device-scale-factor=${String(density)}`, `--window-size=${String(width)},${String(height)}`],
  },
});
