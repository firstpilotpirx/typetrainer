import { Button, Stack, Switch, Text } from "@kit/ui";
import { useState } from "react";
import { combinations, courses, type Lesson, letters } from "./data";
import { Frame, stay } from "./frame";

function stateOf({ state }: Lesson): readonly [string, string] {
  if (state === "passed") return ["✓ passed", "text-success"];
  if (state === "repeat") return ["repeat", "text-danger"];
  return [state === "new" ? "new" : `step ${String(state)} of 4`, "text-text-muted"];
}

function Tile({ lesson, picked, onPick }: { readonly lesson: Lesson; readonly picked: boolean; readonly onPick: () => void }) {
  const [text, tone] = stateOf(lesson);
  const wide = lesson.name.length > 5 ? "col-span-2" : "";
  const look = picked ? "border-accent bg-accent-soft" : "border-border bg-surface";
  return (
    <button type="button" onClick={onPick} className={`cursor-pointer rounded-[10px] border px-1 py-2 text-center ${wide} ${look}`}>
      <div className="font-code text-[18px]">{lesson.name}</div>
      <div className={`text-[12px] ${tone}`}>{text}</div>
    </button>
  );
}

interface CoursesProps {
  readonly course?: "Letters" | "Combinations";
  readonly several?: boolean;
  readonly picked?: readonly string[];
  readonly onStart?: () => void;
}

/** The courses on top, the lessons of the chosen one below. */
export function Courses({ course = "Letters", several = false, picked: first = [], onStart = stay }: CoursesProps) {
  const [isSeveral, setIsSeveral] = useState(several);
  const [picked, setPicked] = useState(first);
  const parts = course === "Letters" ? letters : combinations;
  const next = course === "Letters" ? "a" : "es";
  return (
    <Frame>
      <main className="mx-auto max-w-[860px] px-8 py-8">
        <Stack gap={5}>
          <div className="grid grid-cols-5 gap-3">
            {courses.map(({ name, done, of }) => (
              <button key={name} type="button" className={`cursor-pointer rounded-[12px] border px-4 py-3 text-left ${name === course ? "border-accent bg-accent-soft" : "border-border bg-surface"}`}>
                <div className="font-medium">{name}</div>
                <div className="mt-1 text-[13px] text-text-muted">{`${String(done)} of ${String(of)} passed`}</div>
                <div className="mt-2 h-1 overflow-hidden rounded bg-border"><div className="h-1 bg-success" style={{ width: `${String((100 * done) / of)}%` }} /></div>
              </button>
            ))}
          </div>
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-4">
              <Button size="lg" onClick={onStart}>{isSeveral ? `Start ${String(picked.length)} lessons` : `Continue: ${next}`}</Button>
              <Text tone="muted">{isSeveral ? "They take turns, line by line" : "or click any lesson"}</Text>
            </div>
            <div className="flex items-center gap-5">
              <span className="flex items-center gap-2"><Text>Pick several</Text><Switch aria-label="Pick several" checked={isSeveral} onCheckedChange={setIsSeveral} /></span>
              <span className="flex items-center gap-2"><Text>Capitals</Text><Switch aria-label="Capitals" /></span>
            </div>
          </div>
          {parts.map(({ title, lessons }) => (
            <div key={title}>
              <Text size="small" tone="muted">{title}</Text>
              <div className={`mt-2 grid gap-2 ${course === "Letters" ? "grid-cols-11" : "grid-cols-7"}`}>
                {lessons.map((lesson, at) => (
                  <Tile
                    key={`${lesson.name}${String(at)}`}
                    lesson={lesson}
                    picked={isSeveral && picked.includes(lesson.name)}
                    onPick={() => {
                      if (!isSeveral) onStart();
                      else setPicked(picked.includes(lesson.name) ? picked.filter((name) => name !== lesson.name) : [...picked, lesson.name]);
                    }}
                  />
                ))}
              </div>
            </div>
          ))}
        </Stack>
      </main>
    </Frame>
  );
}
