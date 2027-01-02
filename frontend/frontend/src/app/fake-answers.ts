/** What the trainer answers to a call the test does not care about. */
export function otherAnswer(url: string): Response {
  return url === "/api/version" ? Response.json({ version: "0.1.0" }) : new Response(null, { status: 204 });
}
