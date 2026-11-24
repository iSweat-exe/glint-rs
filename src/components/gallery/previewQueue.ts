import { flushSync } from "react-dom";

/**
 * Gallery previews mount a few at a time instead of all at once.
 *
 * The gallery shows 116 live widget previews. Rendering them in the same task
 * as the panel blocked the main thread for 120–440 ms (dev build), so the open
 * animation's first frames were dropped. Each card now asks for its preview
 * when it scrolls near view, and this queue mounts them right after a frame is
 * painted, one card per `flushSync`, until the frame's budget is spent; the
 * rest wait for the next frame.
 */

type Job = () => void;

/** Main-thread time (ms) given to mounting previews per frame. */
const BUDGET = 5;

const queue = new Set<Job>();
let frame = 0;
let timer = 0;

function run() {
  timer = 0;
  const start = performance.now();
  for (const job of queue) {
    queue.delete(job);
    flushSync(job);
    if (performance.now() - start >= BUDGET) break;
  }
  schedule();
}

function schedule() {
  if (frame || timer || !queue.size) return;
  // After the frame: a task queued from rAF runs once the frame is painted,
  // so the animation's frame goes out first and the work fills the gap.
  frame = requestAnimationFrame(() => {
    frame = 0;
    timer = window.setTimeout(run, 0);
  });
}

/** Queues `job` (sets a card's "show preview" state); returns a cancel. */
export function requestPreview(job: Job): () => void {
  queue.add(job);
  schedule();
  return () => {
    queue.delete(job);
  };
}
