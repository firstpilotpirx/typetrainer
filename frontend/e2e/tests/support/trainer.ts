import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import path from "node:path";
import { createInterface } from "node:readline";

const PROGRAM = path.resolve(
  import.meta.dirname,
  process.env["SUT_BIN"] ?? "../../../../app/app/target/release/typetrainer",
);
/** Printed when the trainer is ready. */
const READY = "Press Ctrl+C to stop";

/** One line of the journal. */
export type JournalLine = Readonly<Record<string, unknown>>;

async function freePort(): Promise<number> {
  const server = createServer().listen(0, "127.0.0.1");
  await once(server, "listening");
  const address = server.address();
  server.close();
  await once(server, "close");
  if (address === null || typeof address === "string") throw new Error("no free port");
  return address.port;
}

/** Rejects when the program ends before it is ready. */
async function ready(program: ChildProcess): Promise<void> {
  if (program.stdout === null) throw new Error("the program prints nothing");
  for await (const line of createInterface({ input: program.stdout })) {
    if (line.includes(READY)) return;
  }
  throw new Error("the trainer did not start");
}

/** The built program with a home folder, settings, a port and a journal of its own. */
export class Trainer {
  private program: ChildProcess | undefined;

  private constructor(
    private readonly home: string,
    private readonly port: number,
  ) {}

  /** A trainer that is not started yet; its tests hold the given words, or the built-in ones when none is given. */
  static async prepare(words: readonly string[] = []): Promise<Trainer> {
    const trainer = new Trainer(await mkdtemp(path.join(tmpdir(), "typetrainer-")), await freePort());
    const lines = [`port: ${String(trainer.port)}`, `journal_folder: ${trainer.journalFolder}`];
    if (words.length > 0) {
      const list = path.join(trainer.home, "words.txt");
      await writeFile(list, words.join("\n"));
      lines.push(`words_file: ${list}`);
    }
    await writeFile(trainer.settingsFile, `${lines.join("\n")}\n`);
    return trainer;
  }

  get url(): string {
    return `http://127.0.0.1:${String(this.port)}`;
  }

  private get settingsFile(): string {
    return path.join(this.home, "settings.yaml");
  }

  private get journalFolder(): string {
    return path.join(this.home, "journal");
  }

  /** Starts it, or starts it again on the same port with the same journal. */
  async start(): Promise<void> {
    if (this.program !== undefined) throw new Error("the trainer runs already");
    this.program = spawn(PROGRAM, ["serve", "--config", this.settingsFile], {
      env: { HOME: this.home },
      stdio: ["ignore", "pipe", "inherit"],
    });
    await ready(this.program);
  }

  /** Interrupts it as Ctrl+C does and waits for its end. */
  async stop(): Promise<void> {
    const { program } = this;
    this.program = undefined;
    if (program === undefined || program.exitCode !== null) return;
    const ended = once(program, "exit");
    program.kill("SIGINT");
    await ended;
  }

  /** Every line of the journal; none before the first test is typed. */
  async journal(): Promise<JournalLine[]> {
    const text = await readFile(path.join(this.journalFolder, "journal.jsonl"), "utf8");
    return text
      .split("\n")
      .filter((line) => line !== "")
      .map((line): JournalLine => JSON.parse(line));
  }

  /** Stops it and deletes everything it wrote. */
  async remove(): Promise<void> {
    await this.stop();
    await rm(this.home, { recursive: true, force: true });
  }
}
