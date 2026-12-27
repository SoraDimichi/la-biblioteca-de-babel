import game from "../game/target/wasm32-unknown-unknown/release/babel.wasm?url";
import type { Control, OpenScreen } from "./messages";

// The page is only a keyboard, a mouse and the text above the picture. The game is WebAssembly and does everything, also every
// pixel: see game/src. The screen in screen.ts shows the picture, and opens the copies of the game that paint it together.

const canvas = document.createElement("canvas");
const overlay = document.createElement("main");
document.body.append(canvas, overlay);

const screen = new Worker(new URL("./screen.ts", import.meta.url), { type: "module" });
let isClosed = false;

/** Shows only the first error: it is the reason for all others. */
function close({ message }: ErrorEvent) {
  if (isClosed) return;
  isClosed = true;
  screen.terminate();
  overlay.textContent = `The library is closed. ${message}`;
}

function control(...control: Control) {
  screen.postMessage(control);
}

function measureWindow() {
  control("Width", window.innerWidth * window.devicePixelRatio);
  control("Height", window.innerHeight * window.devicePixelRatio);
}

/** Tells the game about every key, the mouse and the window. */
function listen() {
  window.addEventListener("resize", measureWindow);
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

window.addEventListener("error", close);
screen.addEventListener("error", close);
screen.addEventListener("message", ({ data }: MessageEvent<string>) => {
  overlay.innerHTML = data;
});

const open: OpenScreen = { module: await WebAssembly.compileStreaming(fetch(game)), canvas: canvas.transferControlToOffscreen() };
screen.postMessage(open, [open.canvas]);
measureWindow();
listen();
