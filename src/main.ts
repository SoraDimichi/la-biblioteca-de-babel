import load from "../game/target/wasm32-unknown-unknown/release/babel.wasm?init";

// The page is only a screen, a keyboard and a mouse. The game is WebAssembly and does everything, also every pixel: see game/src.
// The other side of this file is game/src/page.rs.

type Game = {
  memory: WebAssembly.Memory;
  /** Where the page writes the name of a control: 32 bytes. */
  inbox(): number;
  input(size: number, value: number): void;
  frame(time: number, width: number, height: number): void;
};

const canvas = document.createElement("canvas");
const overlay = document.createElement("main");
document.body.append(canvas, overlay);

// only the first error: it is the reason for all others
const close = (event: ErrorEvent) => {
  overlay.textContent = `The library is closed. ${event.message}`;
};
window.addEventListener("error", close, { once: true });

/** Everything that the game can ask the page to do. */
function createPage(context: CanvasRenderingContext2D, bytes: (at: number, size: number) => Uint8ClampedArray<ArrayBuffer>) {
  return {
    // The picture comes column by column. So the canvas lies on its side, and the style in index.html turns it.
    resize(width: number, height: number) {
      canvas.width = height;
      canvas.height = width;
    },
    show(at: number) {
      const { width, height } = canvas;
      context.putImageData(new ImageData(bytes(at, width * height * 4), width, height), 0, 0);
    },
    overlay(at: number, size: number) {
      overlay.innerHTML = new TextDecoder().decode(bytes(at, size));
    },
  };
}

/** Tells the game about every key, the mouse and the window. The names are in `Game::input` in game/src/game.rs. */
function listen(game: Game) {
  const tell = (control: string, value: number) => {
    const at = game.inbox();
    const { written } = new TextEncoder().encodeInto(control, new Uint8Array(game.memory.buffer, at, 32));
    game.input(written, value);
  };
  window.addEventListener("keydown", (event) => tell(event.code, 1));
  window.addEventListener("keyup", (event) => tell(event.code, 0));
  window.addEventListener("blur", () => tell("Blur", 1));
  document.addEventListener("pointerlockchange", () => tell("Lock", document.pointerLockElement ? 1 : 0));
  document.addEventListener("mousedown", () => {
    tell("Click", 1);
    canvas.requestPointerLock();
  });
  document.addEventListener("mousemove", (event) => {
    tell("MouseX", event.movementX);
    tell("MouseY", event.movementY);
  });
}

async function open() {
  const context = canvas.getContext("2d", { alpha: false });
  if (!context) throw new Error("This browser cannot draw.");

  const page = createPage(context, (at, size) => new Uint8ClampedArray(game.memory.buffer, at, size));
  const { exports } = await load({ page });
  const game = exports as Game;
  listen(game);

  const draw = (time: number) => {
    const { innerWidth, innerHeight, devicePixelRatio } = window;
    game.frame(time, innerWidth * devicePixelRatio, innerHeight * devicePixelRatio);
    requestAnimationFrame(draw);
  };
  requestAnimationFrame(draw);
}

await open();
