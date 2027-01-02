import { type CSSProperties, Fragment, type ReactNode } from "react";
import type { BoardPart, Key } from "./board-parts";

/** The size of a letter of the page, which the keys grow with. */
const LETTER = 16;
const rem = (pixels: number) => `${String(pixels / LETTER)}rem`;

const INSIDE = { width: "max-content", padding: "1.5rem" };

const placeOf = ({ x, y, w, h, turn }: Key): CSSProperties => ({
  left: rem(x),
  top: rem(y),
  width: rem(w),
  height: rem(h),
  borderRadius: "var(--radius-key)",
  ...(turn !== 0 && { rotate: `${String(turn)}deg` }),
});

interface PictureProps {
  readonly parts: readonly BoardPart[];
  /** Draws a key at its place. */
  readonly draw: (key: Key, place: CSSProperties) => ReactNode;
}

/** Any keyboard in its frame, which scrolls when the keyboard is wider. */
export function Picture({ parts, draw }: PictureProps) {
  return (
    <div className="overflow-x-auto rounded-card border border-border" style={{ maxWidth: "100%" }}>
      <div className="mx-auto flex" style={INSIDE}>
        {parts.map(({ name, width, height, keys }) => (
          <div
            key={name}
            role="group"
            aria-label={name}
            className="relative"
            style={{ width: rem(width), height: rem(height) }}
          >
            {keys.map((key) => (
              <Fragment key={`${String(key.x)} ${String(key.y)}`}>{draw(key, placeOf(key))}</Fragment>
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}
