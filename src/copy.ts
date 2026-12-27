import { Kind, type Strip, type ToCopy, type ToPage } from "./messages";

// One copy of the game, in its own thread. All copies get the same keys and the same frames, so they always play the same game.
// Every copy paints its own strip of the picture. The first copy collects the strips and shows them together.
// The other side of this file is game/src/page.rs.

type Game = {
  memory: WebAssembly.Memory;
  /** Where the names of controls go: 32 bytes. */
  inbox(): number;
  input(size: number, value: number): void;
  paint_part(part: number, parts: number): void;
  frame(time: number, width: number, height: number): void;
};

let game: Game;
/** Only the first copy has it. */
let screen: OffscreenCanvasRenderingContext2D | undefined;
let parts = 1;
let strips: Strip[] = [];
let html: string | undefined;

function tell(message: ToPage, transfer: Transferable[] = []) {
  self.postMessage(message, { transfer });
}

/** What the game can ask for during a frame. */
const page = {
  show(at: number, count: number, firstColumn: number, width: number, height: number) {
    const pixels = new Uint8ClampedArray(game.memory.buffer, at, count * 4).slice();
    const strip: Strip = { kind: Kind.Strip, pixels, firstColumn, width, height };
    if (screen) strips.push(strip);
    else tell(strip, [pixels.buffer]);
  },
  overlay(at: number, size: number) {
    html = new TextDecoder().decode(new Uint8Array(game.memory.buffer, at, size));
  },
};

function start(message: ToCopy & { kind: Kind.Start }) {
  game = new WebAssembly.Instance(message.module, { page }).exports as Game;
  parts = message.parts;
  game.paint_part(message.part, parts);
  if (!message.screen) return;

  const context = message.screen.getContext("2d", { alpha: false });
  if (!context) throw new Error("This browser cannot draw.");
  screen = context;
}

/** The picture comes column by column. So the canvas lies on its side, and the style in index.html turns it. */
function put(canvas: OffscreenCanvas, { pixels, firstColumn, width, height }: Strip) {
  if (canvas.width !== height) canvas.width = height;
  if (canvas.height !== width) canvas.height = width;
  if (pixels.length > 0) screen?.putImageData(new ImageData(pixels, height), 0, firstColumn);
}

/** The first copy ends the frame when all strips are there, or when there is no new picture. */
function finish() {
  if (!screen || (strips.length > 0 && strips.length < parts)) return;

  for (const strip of strips) put(screen.canvas, strip);
  tell({ kind: Kind.Shown, html });
  strips = [];
  html = undefined;
}

self.addEventListener("message", ({ data }: MessageEvent<ToCopy>) => {
  switch (data.kind) {
    case Kind.Start:
      return start(data);
    case Kind.Control: {
      const { written } = new TextEncoder().encodeInto(data.name, new Uint8Array(game.memory.buffer, game.inbox(), 32));
      return game.input(written, data.value);
    }
    case Kind.Frame:
      game.frame(data.time, data.width, data.height);
      return finish();
    case Kind.Strip:
      strips.push(data);
      return finish();
  }
});
