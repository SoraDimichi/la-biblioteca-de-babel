/** What the page and the copies of the game tell each other. */
export enum Kind {
  Start,
  Control,
  Frame,
  Strip,
  Shown,
}

/** Some columns of a picture. Width and height are the size of the whole picture. */
export type Strip = { kind: Kind.Strip; pixels: Uint8ClampedArray<ArrayBuffer>; firstColumn: number; width: number; height: number };

/** Only the first copy gets the screen, and the strips of the other copies. */
export type ToCopy =
  | { kind: Kind.Start; module: WebAssembly.Module; part: number; parts: number; screen?: OffscreenCanvas }
  | { kind: Kind.Control; name: string; value: number }
  | { kind: Kind.Frame; time: number; width: number; height: number }
  | Strip;

/** `Shown` ends a frame. It has the HTML above the picture when that is new. */
export type ToPage = Strip | { kind: Kind.Shown; html?: string };
