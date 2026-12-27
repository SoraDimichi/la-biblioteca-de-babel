import type { Answer, Control, OpenCopy, OpenScreen, Strip, Turn } from "./messages";

// The screen has its own thread, so a busy page does not cost frames. At every refresh of the screen it gives all copies of the
// game the same turn. So all of them always play the same game, and every copy paints its own part of the picture.

/** Half of them are enough, but not when the eyes look down or when other programs are busy. */
const MOST_COPIES = 16;

/** A copy of the game, and the memory of its strips that are on the screen. */
type Copy = { worker: Worker; used: ArrayBuffer[] };

const copies: Copy[] = [];
/** The answers to the turns that are not finished, from the oldest turn to the newest. */
const turns: Map<Copy, Answer>[] = [];
/** A picture is on the canvas. It leaves with the next refresh. */
let isWaiting = false;
let controls: Control[] = [];

function open({ module, canvas }: OpenScreen) {
  const context = canvas.getContext("2d", { alpha: false });
  if (!context) throw new Error("This browser cannot draw.");

  const parts = Math.min(navigator.hardwareConcurrency, MOST_COPIES);
  for (let part = 0; part < parts; part++) {
    const worker = new Worker(new URL("./copy.ts", import.meta.url), { type: "module" });
    const copy: Copy = { worker, used: [] };
    worker.addEventListener("message", ({ data }: MessageEvent<Answer>) => receive(context, copy, data));
    worker.postMessage({ module, part, parts } satisfies OpenCopy);
    copies.push(copy);
  }
  self.addEventListener("message", ({ data }: MessageEvent<Control>) => controls.push(data));
  requestAnimationFrame(refresh);
}

/** The screen takes the picture on the canvas. Now the next turn starts, also when the last one is not finished yet. */
function refresh(time: number) {
  requestAnimationFrame(refresh);
  isWaiting = false;
  // a third turn would only wait in line
  if (turns.length > 1) return;

  for (const copy of copies) {
    copy.worker.postMessage({ time, controls, used: copy.used } satisfies Turn, copy.used);
    copy.used = [];
  }
  controls = [];
  turns.push(new Map());
}

function receive(context: OffscreenCanvasRenderingContext2D, copy: Copy, answer: Answer) {
  turns.find((answers) => !answers.has(copy))?.set(copy, answer);
  showNext(context);
}

/** Shows the oldest turn when all copies have answered. So a picture never has parts of two turns. A refresh of the screen gets only
 * one picture: after a late picture the next one waits, and from then on there is one in reserve. */
function showNext(context: OffscreenCanvasRenderingContext2D) {
  const [oldest] = turns;
  if (isWaiting || !oldest || oldest.size < copies.length) return;

  turns.shift();
  const [first] = oldest.values();
  if (first?.html !== undefined) self.postMessage(first.html);
  for (const [copy, { strip }] of oldest) {
    if (!strip) continue;
    put(context, strip);
    copy.used.push(strip.pixels.buffer);
    isWaiting = true;
  }
  showNext(context);
}

/** The picture comes column by column. So the canvas lies on its side, and the style in index.html turns it. */
function put(context: OffscreenCanvasRenderingContext2D, { pixels, firstColumn, width, height }: Strip) {
  const { canvas } = context;
  if (canvas.width !== height) canvas.width = height;
  if (canvas.height !== width) canvas.height = width;
  if (pixels.length > 0) context.putImageData(new ImageData(pixels, height), 0, firstColumn);
}

self.addEventListener("message", ({ data }: MessageEvent<OpenScreen>) => open(data), { once: true });
