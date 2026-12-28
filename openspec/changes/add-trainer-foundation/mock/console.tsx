import { ErrorLine, ErrorReport, Info, Success, Terminal, Text } from "@kit/console";

function Prompt({ command }: { readonly command: string }) {
  return (
    <>
      <Text look="dim">$ </Text>
      <Text look="bold">{command}</Text>
      {"\n"}
    </>
  );
}

/** What the start command prints: a start, a second start, a busy port and a wrong setting. */
export default function Console() {
  return (
    <main className="bg-background p-6">
      <Terminal title="typetrainer" className="mx-auto max-w-3xl">
        <Prompt command="typetrainer serve" />
        <Success>typetrainer 0.1.0 is running: http://127.0.0.1:4747</Success>
        <Text look="dim">Press Ctrl+C to stop</Text>
        {"\n\n"}
        <Prompt command="typetrainer serve" />
        <Info>already running: http://127.0.0.1:4747</Info>
        {"\n"}
        <Prompt command="typetrainer serve" />
        <ErrorLine>port 4747 is used by another program</ErrorLine>
        <Text look="dim">Set another one, such as port: 4748, in ~/.config/typetrainer/config.yaml</Text>
        {"\n\n"}
        <Prompt command="typetrainer serve" />
        <ErrorReport
          file="~/.config/typetrainer/config.yaml"
          line={1}
          code="port: abc"
          column={7}
          length={3}
          reason="a number from 1024 to 65535 is needed"
          hint="for example port: 4747"
        />
      </Terminal>
    </main>
  );
}
