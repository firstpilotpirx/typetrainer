import { Keyboard } from "./keyboard";

const DACTYLS = [["dactyl_3x5", "Dactyl 3×5"], ["dactyl_3x6", "Dactyl 3×6"], ["dactyl_4x6", "Dactyl 4×6"]] as const;

/** The three Dactyls one under another. */
export default function Dactyls() {
  return (
    <div className="flex flex-col items-center gap-6 bg-background px-8 py-8 text-text">
      {DACTYLS.map(([id, name]) => (
        <div key={id}><h2 className="mb-2 text-center text-[18px] font-semibold">{name}</h2><Keyboard board={id} layout="qwerty" /></div>
      ))}
    </div>
  );
}
