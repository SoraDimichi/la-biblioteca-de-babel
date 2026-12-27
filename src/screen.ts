import type { Answer, Control, OpenCopy, OpenScreen, Strip, Turn } from "./messages";

// The screen has its own thread, so a busy page does not cost frames. At every refresh, all copies of the game play the same turn.
// So all of them always see the same, and every copy paints its own part of the picture.

/** Half of them are enough, but not when the eyes look down or when other programs are busy. */
const MOST_COPIES = 16;

/** Opens a copy of the game in its own thread. It plays one turn after the other. */
function openCopy(message: OpenCopy) {
  const worker = new Worker(new URL("./copy.ts", import.meta.url), { type: "module" });
  const asked: ((answer: Answer) => void)[] = [];
  const strips: ArrayBuffer[] = [];
  worker.addEventListener("message", ({ data }: MessageEvent<Answer>) => {
    if (data.strip) strips.push(data.strip.pixels.buffer);
    asked.shift()?.(data);
  });
  worker.postMessage(message);

  return (time: number, controls: Control[]) => {
    // the copy uses the memory of its strips again, but the last strip can still wait for the screen
    const used = strips.splice(0, strips.length - 1);
    worker.postMessage({ time, controls, used } satisfies Turn, used);
    return new Promise<Answer>((resolve) => asked.push(resolve));
  };
}

function open({ module, canvas }: OpenScreen) {
  const context = canvas.getContext("2d", { alpha: false });
  if (!context) throw new Error("This browser cannot draw.");

  const parts = Math.min(navigator.hardwareConcurrency, MOST_COPIES);
  const copies = Array.from({ length: parts }, (_, part) => openCopy({ module, part, parts }));
  const controls: Control[] = [];
  self.addEventListener("message", ({ data }: MessageEvent<Control>) => controls.push(data));

  let turns = 0;
  let pictureIsTaken: Promise<unknown> = Promise.resolve();

  const refresh = async (time: number) => {
    requestAnimationFrame(refresh);
    // a third turn would only wait in line
    if (turns > 1) return;

    turns++;
    const news = controls.splice(0);
    const answers = await Promise.all(copies.map((play) => play(time, news)));
    // A refresh takes only one picture. After a late picture the next one waits here, and from then on there is one in reserve.
    await pictureIsTaken;
    turns--;
    if (!show(context, answers)) return;
    // in the refresh itself it is too early for the next picture: then the browser skips refreshes
    pictureIsTaken = new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve)));
  };
  requestAnimationFrame(refresh);
}

/** Shows a turn that all copies have played, and tells if it has a new picture. */
function show(context: OffscreenCanvasRenderingContext2D, answers: Answer[]) {
  const [first] = answers;
  if (first?.html !== undefined) self.postMessage(first.html);
  const strips = answers.flatMap(({ strip }) => strip ?? []);
  for (const strip of strips) put(context, strip);
  return strips.length > 0;
}

/** The picture comes column by column. So the canvas lies on its side, and the style in index.html turns it. */
function put(context: OffscreenCanvasRenderingContext2D, { pixels, firstColumn, width, height }: Strip) {
  const { canvas } = context;
  if (canvas.width !== height) canvas.width = height;
  if (canvas.height !== width) canvas.height = width;
  if (pixels.length > 0) context.putImageData(new ImageData(pixels, height), 0, firstColumn);
}

self.addEventListener("message", ({ data }: MessageEvent<OpenScreen>) => open(data), { once: true });
// the page hears only of thrown errors, so a mistake in a turn becomes one
self.addEventListener("unhandledrejection", ({ reason }) => {
  throw reason;
});
