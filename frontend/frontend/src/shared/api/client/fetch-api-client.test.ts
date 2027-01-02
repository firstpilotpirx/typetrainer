import { afterEach, expect, it, vi } from "vitest";
import { RecordKeysResponse, StatusResponse } from "..";
import { AnswerRefusedError } from "./answer-refused-error";
import { FetchApiClient } from "./fetch-api-client";
import { TrainerSilentError } from "./trainer-silent-error";

const status = { method: "GET", path: "/api/status", answer: StatusResponse } as const;

function answerWith(response: Response) {
  const fetching = vi.fn(() => Promise.resolve(response));
  vi.stubGlobal("fetch", fetching);
  return fetching;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

it("gives the checked answer", async () => {
  answerWith(Response.json({ name: "typetrainer", version: "0.1.0", typing: false }));

  await expect(new FetchApiClient().call(status)).resolves.toEqual({
    name: "typetrainer",
    version: "0.1.0",
    typing: false,
  });
});

it("refuses an answer of another shape", async () => {
  answerWith(Response.json({ name: "typetrainer" }));

  await expect(new FetchApiClient().call(status)).rejects.toThrow();
});

it("sends a body as JSON, also while the page is closed", async () => {
  const fetching = answerWith(new Response(null, { status: 204 }));

  await new FetchApiClient().call({
    method: "POST",
    path: "/api/tests/1/keys",
    body: { keys: [] },
    answer: RecordKeysResponse,
    keepalive: true,
  });

  expect(fetching).toHaveBeenCalledWith("/api/tests/1/keys", {
    method: "POST",
    keepalive: true,
    body: '{"keys":[]}',
    headers: { "Content-Type": "application/json" },
  });
});

it("tells the reason of a refusal", async () => {
  answerWith(Response.json({ message: "no such test" }, { status: 404 }));

  await expect(new FetchApiClient().call(status)).rejects.toEqual(new AnswerRefusedError(404, "no such test"));
});

it("tells a silent trainer from a refusing one", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(() => Promise.reject(new TypeError("failed"))),
  );

  await expect(new FetchApiClient().call(status)).rejects.toBeInstanceOf(TrainerSilentError);
});
