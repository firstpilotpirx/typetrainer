import { Code, Dot, Heading, KeyValue, Row, Stack, Text } from "@kit/ui";

// Invented data, kept in the file.
const facts = [
  { key: "Version", value: "0.1.0" },
  { key: "Address", value: "http://127.0.0.1:4747" },
  { key: "Open to", value: "this computer only" },
  { key: "Settings", value: "~/.config/typetrainer/config.yaml" },
];

/** The start page in one of its two states. */
export function StartPage({ running }: { readonly running: boolean }) {
  return (
    <main className="flex min-h-160 items-center justify-center bg-background p-8">
      <Stack gap={6} className="w-full max-w-lg">
        <Stack gap={2}>
          <Heading level={1}>typetrainer</Heading>
          <Text tone="muted">Practise the letters you miss, on real words.</Text>
        </Stack>
        <Row gap={2} role="status">
          <Dot tone={running ? "added" : "danger"} />
          <Text className="font-semibold">{running ? "The trainer is running" : "The trainer does not answer"}</Text>
        </Row>
        {running ? (
          <KeyValue items={facts} />
        ) : (
          <Text>
            Start it again with <Code>typetrainer serve</Code>. This page comes back by itself.
          </Text>
        )}
      </Stack>
    </main>
  );
}
