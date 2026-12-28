import { Button, Heading, Row, SegmentedControl, Stack, Text } from "@kit/ui";
import { useState } from "react";
import { accuracyOf, choices } from "./data";

const picked = ["th", "r", "ou"];
const weakBelow = 92;

/** The choice of practice: the weak spots with one button, or letters and combinations picked by hand. */
export function Practice({ onStart }: { readonly onStart: (spots: string) => void }) {
  const [kind, setKind] = useState<keyof typeof choices>("letters");
  const [chosen, setChosen] = useState<readonly string[]>([]);

  function toggle(name: string) {
    setChosen(chosen.includes(name) ? chosen.filter((other) => other !== name) : [...chosen, name]);
  }

  return (
    <Stack gap={8} className="mx-auto max-w-5xl py-8">
      <div className="flex items-center justify-between rounded-[16px] border border-border bg-surface p-8">
        <div>
          <Heading level={2}>Your weak spots now</Heading>
          <div className="mt-4 flex gap-8">
            {picked.map((name) => (
              <div key={name}>
                <div className="font-code text-[48px] leading-tight font-semibold">{name}</div>
                <Text size="small" tone="muted">{`${String(accuracyOf(name))} % right`}</Text>
              </div>
            ))}
          </div>
        </div>
        <Button
          size="lg"
          onClick={() => {
            onStart(picked.join(" "));
          }}
        >
          Practise these
        </Button>
      </div>
      <Stack gap={4}>
        <Row className="justify-between">
          <Heading level={2}>Or choose yourself</Heading>
          <SegmentedControl
            aria-label="What to practise"
            options={[
              { value: "letters", label: "Letters" },
              { value: "two", label: "2 letters" },
              { value: "three", label: "3 letters" },
              { value: "four", label: "4 letters" },
            ]}
            value={kind}
            onValueChange={(value) => {
              if (value in choices) setKind(value as keyof typeof choices);
            }}
          />
        </Row>
        <div className="grid grid-cols-13 gap-2">
          {choices[kind].map((name) => {
            const right = accuracyOf(name);
            const on = chosen.includes(name);
            return (
              <button
                key={name}
                type="button"
                aria-pressed={on}
                onClick={() => {
                  toggle(name);
                }}
                className={`cursor-pointer rounded-[12px] border px-3 py-2 text-center ${on ? "border-accent bg-accent-soft" : "border-border bg-surface hover:bg-surface-hover"}`}
              >
                <div className="font-code text-[26px] font-semibold">{name}</div>
                <div className={`text-[13px] ${right < weakBelow ? "text-danger" : "text-text-muted"}`}>{`${String(right)} %`}</div>
              </button>
            );
          })}
        </div>
        <Row gap={4}>
          <Button
            variant="secondary"
            disabled={chosen.length === 0}
            onClick={() => {
              onStart(chosen.join(" "));
            }}
          >
            {chosen.length === 0 ? "Practise chosen" : `Practise ${chosen.join(", ")}`}
          </Button>
          <Text size="small" tone="muted">
            A short warm-up first, then real words.
          </Text>
        </Row>
      </Stack>
    </Stack>
  );
}
