import type { Answer, OpenCopy, Turn } from "./messages";

// One copy of the game, in its own thread. It plays every turn and paints its own part of the picture.
// The other side of this file is game/src/page.rs.

type Game = {
  memory: WebAssembly.Memory;
  /** Where the names of controls go: 32 bytes. */
  inbox(): number;
  input(size: number, value: number): void;
  paint_part(part: number, parts: number): void;
  frame(time: number): void;
};

function open({ module, part, parts }: OpenCopy) {
  let answer: Answer = {};
  // New memory for every strip would be 1 GB in a second. The browser stops the game when it cleans that up.
  let spare: ArrayBuffer[] = [];
  const page = {
    show(at: number, count: number, firstColumn: number, width: number, height: number) {
      const size = count * 4;
      spare = spare.filter((memory) => memory.byteLength === size);
      const pixels = new Uint8ClampedArray(spare.pop() ?? new ArrayBuffer(size));
      pixels.set(new Uint8ClampedArray(game.memory.buffer, at, size));
      answer.strip = { pixels, firstColumn, width, height };
    },
    overlay(at: number, size: number) {
      answer.html = new TextDecoder().decode(new Uint8Array(game.memory.buffer, at, size));
    },
  };
  const game = new WebAssembly.Instance(module, { page }).exports as Game;
  game.paint_part(part, parts);

  self.addEventListener("message", ({ data: { time, controls, used } }: MessageEvent<Turn>) => {
    answer = {};
    spare.push(...used);
    for (const [name, value] of controls) {
      const { written } = new TextEncoder().encodeInto(name, new Uint8Array(game.memory.buffer, game.inbox(), 32));
      game.input(written, value);
    }
    game.frame(time);
    self.postMessage(answer, { transfer: answer.strip ? [answer.strip.pixels.buffer] : [] });
  });
}

self.addEventListener("message", ({ data }: MessageEvent<OpenCopy>) => open(data), { once: true });
