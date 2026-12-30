import { Stack } from "@kit/ui";
import { Keyboard } from "./keyboard";

function stay() {
  return undefined;
}

/** The other keyboards of the same part. */
export default function Boards() {
  return (
    <div className="bg-background px-8 text-text">
      <Stack gap={8} className="mx-auto max-w-5xl py-8">
        <Keyboard start="standard" startLayout="qwerty" onPick={stay} />
        <Keyboard start="3x6" startLayout="colemak-dh" onPick={stay} />
        <Keyboard start="4x6" startLayout="qwerty" onPick={stay} />
      </Stack>
    </div>
  );
}
