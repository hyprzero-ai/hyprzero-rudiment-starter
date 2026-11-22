// Control-worker utilities, NOT native DSP callbacks. Generate ./sdk from the
// matching host first (README). Types come from Rust, not a parallel schema.
import type { Client } from "../sdk/typescript/media.ts";

type Waveforms = Pick<Client, "waveform" | "releaseWaveform">;
type Analysis = Pick<Client, "beatGrid" | "releaseBeatGrid">;

// A small bounded request suitable for an inspector/agent utility. A long-lived
// view should retain its subscription and poll on worker wakes instead.
export async function overview(
  media: Waveforms,
  epoch: string,
  resource: string,
  endFrame: string,
  signal: AbortSignal,
) {
  const view = "starter-overview"; // unique within this consumer
  try {
    for (let attempt = 0; attempt < 20; attempt++) {
      signal.throwIfAborted();
      const reply = await media.waveform({
        epoch,
        view,
        resource,
        start_frame: "0",
        end_frame: endFrame,
        pixels: 256,
        channel_offset: 0,
        max_channels: 2,
        quality: "overview",
      });
      signal.throwIfAborted();
      if (reply.status === "ready") return reply.data;
      await new Promise<void>((resolve) => setTimeout(resolve, 100));
    }
    throw new Error(
      "Waveform is still preparing; retry explicitly or use a retained view",
    );
  } finally {
    await media.releaseWaveform({ epoch, view });
  }
}

// Retained analysis consumer: call poll on worker wakes and close on view/run
// retirement. Does not download models, start Sync, or edit an authored grid.
export function beatAnalysis(media: Analysis, epoch: string, resource: string) {
  const view = "starter-beats";
  let closed = false;
  let ticket: string | null = null;
  return {
    async poll(offset = 0) {
      if (closed) throw new Error("Analysis view is closed");
      if (offset !== 0 && ticket === null) {
        throw new Error("Read the first page before continuing");
      }
      const result = await media.beatGrid({
        epoch,
        view,
        resource,
        expected_ticket: offset === 0 ? null : ticket,
        offset,
        limit: 64,
      });
      if (closed) {
        throw new Error("Analysis view was closed during the request");
      }
      if (offset === 0) {
        ticket = result.status === "ready" ? result.ticket : null;
      }
      return result; // NoPulse / EventsOnly are valid; do not invent a BPM.
    },
    async close() {
      if (closed) return;
      closed = true;
      await media.releaseBeatGrid({ epoch, view });
    },
  };
}
