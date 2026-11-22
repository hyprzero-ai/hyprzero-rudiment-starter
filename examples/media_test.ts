import { beatAnalysis, overview } from "./media.ts";

function equal(actual: number, expected: number) {
  if (actual !== expected) {
    throw new Error(`Expected ${expected}, got ${actual}`);
  }
}

Deno.test("waveform cancellation releases the host subscription", async () => {
  const cancel = new AbortController();
  const calls: string[] = [];
  let rejected = false;
  try {
    await overview(
      {
        waveform: async (query) => {
          calls.push(query.resource);
          cancel.abort();
          return { status: "pending", ticket: "42" };
        },
        releaseWaveform: async (query) => {
          calls.push(query.view);
          return { released: true };
        },
      },
      "7",
      "granted-resource",
      "48000",
      cancel.signal,
    );
  } catch (error) {
    rejected = error instanceof DOMException && error.name === "AbortError";
  }
  if (!rejected || calls.join(",") !== "granted-resource,starter-overview") {
    throw new Error("Cancelled overview must release exactly its own view");
  }
});

Deno.test("analysis remains explicit, bounded and terminal after release", async () => {
  let polls = 0;
  let releases = 0;
  const view = beatAnalysis(
    {
      beatGrid: async (query) => {
        if (
          query.limit !== 64 || query.expected_ticket !== null
        ) throw new Error("Unexpected page");
        polls++;
        return {
          status: "pending",
          ticket: "43",
          progress: 0.2,
          stage: "analyze",
        };
      },
      releaseBeatGrid: async () => {
        releases++;
        return { released: true };
      },
    },
    "7",
    "granted-resource",
  );
  equal(polls, 0);
  if ((await view.poll()).status !== "pending") {
    throw new Error("Expected progress");
  }
  await view.close();
  await view.close();
  let rejected = false;
  try {
    await view.poll();
  } catch {
    rejected = true;
  }
  if (!rejected) throw new Error("Terminal release failed");
  equal(polls, 1);
  equal(releases, 1);
});
