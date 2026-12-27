import game from "../game/target/wasm32-unknown-unknown/release/babel.wasm?url";
import { Kind, type ToCopy, type ToPage } from "./messages";

// The page is only a screen, a keyboard and a mouse. The game is WebAssembly and does everything, also every pixel: see game/src.
// Several copies of the game play in step, and every copy paints its own strip of the picture: see copy.ts.

/** More copies do not make the game faster. */
const MOST_COPIES = 8;

const canvas = document.createElement("canvas");
const overlay = document.createElement("main");
document.body.append(canvas, overlay);

let isClosed = false;
window.addEventListener("error", close);

const first = openCopy();
const copies = [first, ...Array.from({ length: Math.min(navigator.hardwareConcurrency, MOST_COPIES) - 1 }, openCopy)];

function openCopy() {
  const copy = new Worker(new URL("./copy.ts", import.meta.url), { type: "module" });
  copy.addEventListener("error", close);
  return copy;
}

/** Shows only the first error: it is the reason for all others. */
function close({ message }: ErrorEvent) {
  if (isClosed) return;
  isClosed = true;
  overlay.textContent = `The library is closed. ${message}`;
  for (const copy of copies) copy.terminate();
}

function tell(message: ToCopy) {
  for (const copy of copies) copy.postMessage(message);
}

function control(name: string, value: number) {
  tell({ kind: Kind.Control, name, value });
}

/** Tells the game about every key, the mouse and the window. The names are in `Game::input` in game/src/game.rs. */
function listen() {
  window.addEventListener("keydown", (event) => control(event.code, 1));
  window.addEventListener("keyup", (event) => control(event.code, 0));
  window.addEventListener("blur", () => control("Blur", 1));
  document.addEventListener("pointerlockchange", () => control("Lock", document.pointerLockElement ? 1 : 0));
  document.addEventListener("mousedown", () => {
    control("Click", 1);
    canvas.requestPointerLock();
  });
  document.addEventListener("mousemove", (event) => {
    control("MouseX", event.movementX);
    control("MouseY", event.movementY);
  });
}

function draw(time: number) {
  const { innerWidth, innerHeight, devicePixelRatio } = window;
  tell({ kind: Kind.Frame, time, width: innerWidth * devicePixelRatio, height: innerHeight * devicePixelRatio });
}

function receive({ data }: MessageEvent<ToPage>) {
  if (data.kind === Kind.Strip) return first.postMessage(data, [data.pixels.buffer]);

  if (data.html !== undefined) overlay.innerHTML = data.html;
  requestAnimationFrame(draw);
}

const module = await WebAssembly.compileStreaming(fetch(game));
const screen = canvas.transferControlToOffscreen();
for (const [part, copy] of copies.entries()) {
  const start: ToCopy = { kind: Kind.Start, module, part, parts: copies.length };
  if (copy === first) copy.postMessage({ ...start, screen }, [screen]);
  else copy.postMessage(start);
  copy.addEventListener("message", receive);
}
listen();
requestAnimationFrame(draw);
