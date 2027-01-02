import { Keyboard } from "./keyboard";
import { GROUPS } from "./shapes";

/** Every keyboard of the list. */
export default function Boards() {
  return (
    <div className="bg-background px-8 py-8 text-text">
      <div className="grid w-fit grid-cols-2 items-start gap-x-8 gap-y-6">
        {GROUPS.flatMap(([, boards]) => boards.map(([id, name]) => (
          <div key={id}><h2 className="mb-2 text-center text-[18px] font-semibold">{name}</h2><Keyboard board={id} layout="qwerty" /></div>
        )))}
      </div>
    </div>
  );
}
