/** Something happened to a key, the mouse or the window. The names are in `Screen::input` in game/src/screen.rs. */
export type Control = [name: string, value: number];

/** One frame of the game. All copies get the same turns. A copy also gets back the memory of its strips that are on the screen. */
export type Turn = { time: number; controls: Control[]; used: ArrayBuffer[] };

/** Some columns of a picture. Width and height are the size of the whole picture. */
export type Strip = { pixels: Uint8ClampedArray<ArrayBuffer>; firstColumn: number; width: number; height: number };

/** What is new after a turn: the strip of this copy, and the HTML above the picture. */
export type Answer = { strip?: Strip; html?: string };

/** The first message to the screen, and the first message to a copy of the game. */
export type OpenScreen = { module: WebAssembly.Module; canvas: OffscreenCanvas };
export type OpenCopy = { module: WebAssembly.Module; part: number; parts: number };
