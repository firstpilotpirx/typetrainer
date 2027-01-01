import { LineChart } from "@kit/charts";
import { Button, Heading, Kbd, Row, Stack, Text } from "@kit/ui";
import { Frame, stay } from "./frame";

const speed = [38, 41, 36, 40, 44, 42, 45, 43, 46, 44].map((value, at) => ({ name: `${String((at + 1) * 15)} s`, speed: value }));

function Figure({ value, unit, label }: { readonly value: string; readonly unit: string; readonly label: string }) {
  return (
    <div>
      <Text tone="muted">{label}</Text>
      <div className="font-code text-[56px] leading-none font-semibold tabular-nums">{value}<span className="ml-2 text-[20px] font-normal text-text-muted">{unit}</span></div>
    </div>
  );
}

/** The results of a lesson and the ways on. */
export function LessonResults({ onNext = stay }: { readonly onNext?: () => void }) {
  return (
    <Frame>
      <main className="px-8">
        <Stack gap={8} className="mx-auto max-w-5xl py-8">
          <Row className="items-end justify-between">
            <Row gap={8}>
              <Figure label="Speed" value="42" unit="wpm" />
              <Figure label="Accuracy" value="97" unit="%" />
              <Figure label="Consistency" value="78" unit="%" />
            </Row>
            <Row gap={3}>
              <Button variant="secondary" size="lg">Courses</Button>
              <Button variant="secondary" size="lg">Again <Kbd>Tab</Kbd></Button>
              <Button size="lg" onClick={onNext}>Next lesson: l</Button>
            </Row>
          </Row>
          <Stack gap={4}>
            <Heading level={2}>Lesson</Heading>
            <div className="w-[320px] rounded-[12px] border border-border bg-surface px-5 py-4">
              <div className="flex items-center justify-between"><span className="font-code text-[22px] font-semibold">a</span><span className="text-[13px] font-medium text-success">Passed</span></div>
              <div className="mt-2 font-code text-[18px] tabular-nums"><span className="text-text-muted">91 % → </span>98 %</div>
            </div>
          </Stack>
          <LineChart title="Speed during the lesson" data={speed} series={[{ key: "speed", label: "Speed" }]} unit="wpm" className="h-44 [&_ul]:hidden" />
        </Stack>
      </main>
    </Frame>
  );
}

export default function Screen() {
  return <LessonResults />;
}
