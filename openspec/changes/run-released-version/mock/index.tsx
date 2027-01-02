import { ErrorLine, Info, Success, Terminal, Text, Warning } from "@kit/console";

function Prompt({ command }: { readonly command: string }) {
  return (
    <>
      <Text look="dim">$ </Text>
      <Text look="bold">{command}</Text>
      {"\n"}
    </>
  );
}

/** The commands of the permanent run: on, its state, an update that went well, one that failed, and off. */
export default function Service() {
  return (
    <main className="bg-background p-6">
      <Terminal title="typetrainer service" className="mx-auto max-w-3xl">
        <Prompt command="typetrainer service on" />
        <Success>typetrainer 0.10.0 always runs: http://127.0.0.1:4747</Success>
        <Text look="dim">It starts by itself after a login. Turn it off: typetrainer service off</Text>
        {"\n\n"}
        <Prompt command="typetrainer service status" />
        <Success>typetrainer 0.10.0 always runs: http://127.0.0.1:4747</Success>
        {"\n"}
        <Prompt command="typetrainer service update" />
        <Info>a test is under way: the update waits for its end</Info>
        <Success>typetrainer 0.11.0 always runs: http://127.0.0.1:4747</Success>
        {"\n"}
        <Prompt command="typetrainer service update" />
        <ErrorLine>typetrainer 0.12.0 did not start; 0.11.0 runs again</ErrorLine>
        <Text look="dim">  the word list cannot be read</Text>
        {"\n\n"}
        <Prompt command="typetrainer service status" />
        <Success>typetrainer 0.11.0 always runs: http://127.0.0.1:4747</Success>
        <Warning>the update to 0.12.0 failed on 2027-01-05 18:20</Warning>
        <Text look="dim">  the word list cannot be read</Text>
        {"\n\n"}
        <Prompt command="typetrainer service off" />
        <Success>the trainer no longer runs by itself</Success>
        {"\n"}
        <Prompt command="typetrainer service status" />
        <Info>the trainer does not run by itself</Info>
        <Text look="dim">Turn it on: typetrainer service on</Text>
      </Terminal>
    </main>
  );
}
