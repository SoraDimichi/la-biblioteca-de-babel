import load from "../game/target/wasm32-unknown-unknown/release/babel.wasm?init";

// The page is only a screen, a keyboard and a mouse. The game is WebAssembly and decides everything: see game/src.
// The other side of this file is game/src/page.rs.

type Game = {
  memory: WebAssembly.Memory;
  start(): void;
  /** Where the page writes the name of a control: 32 bytes. */
  inbox(): number;
  input(size: number, value: number): void;
  frame(time: number, width: number, height: number, density: number): void;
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
function createPage(gl: WebGL2RenderingContext, bytes: (at: number, size: number) => Uint8Array) {
  const text = (at: number, size: number) => new TextDecoder().decode(bytes(at, size));
  const stack = gl.TEXTURE_2D_ARRAY;

  return {
    program(vertexAt: number, vertexSize: number, fragmentAt: number, fragmentSize: number) {
      const program = gl.createProgram();
      const attach = (type: GLenum, source: string) => {
        const shader = gl.createShader(type);
        if (!shader) throw new Error("the graphics card is lost");
        gl.shaderSource(shader, source);
        gl.compileShader(shader);
        gl.attachShader(program, shader);
        return gl.getShaderInfoLog(shader);
      };
      const logs = [attach(gl.VERTEX_SHADER, text(vertexAt, vertexSize)), attach(gl.FRAGMENT_SHADER, text(fragmentAt, fragmentSize))];
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error([...logs, gl.getProgramInfoLog(program)].join("\n"));
      gl.useProgram(program);
      gl.enable(gl.DEPTH_TEST);
      gl.bindBufferBase(gl.UNIFORM_BUFFER, 0, gl.createBuffer());
    },
    mesh(at: number, size: number) {
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, bytes(at, size), gl.STATIC_DRAW);
      // a vertex is two vec3
      [0, 1].map((part) => gl.vertexAttribPointer(part, 3, gl.FLOAT, false, 24, part * 12));
      [0, 1].map((part) => gl.enableVertexAttribArray(part));
    },
    pictures(width: number, height: number, count: number) {
      gl.bindTexture(stack, gl.createTexture());
      gl.texStorage3D(stack, Math.floor(Math.log2(Math.max(width, height))) + 1, gl.SRGB8_ALPHA8, width, height, count);
      gl.texParameteri(stack, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(stack, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(stack, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      const sharp = gl.getExtension("EXT_texture_filter_anisotropic");
      if (sharp) gl.texParameterf(stack, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    },
    paint(width: number, height: number, first: number, count: number, at: number) {
      const pixels = bytes(at, width * height * count * 4);
      gl.texSubImage3D(stack, 0, 0, 0, first, width, height, count, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
      gl.generateMipmap(stack);
    },
    resize(width: number, height: number) {
      canvas.width = width;
      canvas.height = height;
      gl.viewport(0, 0, width, height);
    },
    draw(viewAt: number, viewSize: number, vertices: number, copies: number) {
      gl.bufferData(gl.UNIFORM_BUFFER, bytes(viewAt, viewSize), gl.STREAM_DRAW);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, vertices, copies);
    },
    overlay(at: number, size: number) {
      overlay.innerHTML = text(at, size);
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
  const gl = canvas.getContext("webgl2", { alpha: false });
  if (!gl) throw new Error("This browser has no WebGL 2.");

  const page = createPage(gl, (at, size) => new Uint8Array(game.memory.buffer, at, size));
  const { exports } = await load({ page });
  const game = exports as Game;

  game.start();
  canvas.addEventListener("webglcontextlost", (event) => event.preventDefault());
  canvas.addEventListener("webglcontextrestored", () => game.start());
  listen(game);

  const draw = (time: number) => {
    game.frame(time, window.innerWidth, window.innerHeight, window.devicePixelRatio);
    requestAnimationFrame(draw);
  };
  requestAnimationFrame(draw);
}

await open();
