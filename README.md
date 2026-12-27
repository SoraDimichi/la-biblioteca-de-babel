# La Biblioteca de Babel

A 2.5D first-person exploration game inside Jorge Luis Borges' [Library of Babel](https://en.wikipedia.org/wiki/The_Library_of_Babel) — an infinite hexagonal tower where every possible book exists.

**[Play it here](https://soradimichi.github.io/la-biblioteca-de-babel/)**

## This game is 2.5D

**This game is 2.5D, not 3D. This is its most important rule.**

- The map is flat. It has no heights.
- For every column of the picture, one ray goes over the map. This technique is a raycaster.
- The spiral is a mathematical trick. The height of the stairs follows from the angle around the shaft, so the floor rises when you walk around.
- When you look a little up or down, the picture only slides, and upright lines stay upright. When you look further, the flat picture also tilts. The map stays flat, and one ray still paints one line.
- The balusters of the railing are flat pictures that always face you.
- There are no 3D models, no triangles, no 3D camera and no WebGL. Rust paints every pixel.

Do not add real 3D to this project. When something looks impossible in 2.5D, find a mathematical trick. A test checks that no script of the game uses WebGL or WebGPU.

## Concept

> *The universe (which others call the Library) is composed of an indefinite, perhaps infinite, number of hexagonal galleries.*
> — Jorge Luis Borges, 1941

You stand inside a hexagonal tower that extends infinitely upward and downward. Every wall is lined with bookshelves. Every book contains a unique, deterministic sequence of 25 symbols — the same book at the same location always has the same text. The library is total: somewhere in its infinite shelves, every possible arrangement of characters exists.

Walk the spiral. Pick a book. Read gibberish — or perhaps find meaning.

## Controls

| Key | Action |
|-----|--------|
| **Click** | Lock the mouse, then open the book in the middle of the screen |
| **Mouse**, **left / right arrow** | Look around |
| **W / S**, **up / down arrow** | Walk |
| **A / D** | Step to the side. In an open book: flip pages |
| **Space** | Close the book |
| **Escape** | Free the mouse |
| **F3** | Hide or show the frames per second, at the top left |

## Technical

- The game is Rust, compiled to WebAssembly. It has no dependencies.
- Up to 16 copies of the game play in step, each in its own thread. All copies get the same keys, mouse and time, and every copy paints its own strip of the picture. This works because a raycaster paints every column alone.
- The screen has its own thread too. It is the clock, and it puts the strips together. So a busy page or a busy computer costs almost no frames.
- The page is a small piece of TypeScript: it only sends keys and mouse.
- The only light is just behind your eyes. Far things are black.
- The stairs are dark wood, like in an old private library: open steps, turned balusters and one curved handrail. They wind up around a round shaft, like in a lighthouse. In front of every bookcase they climb exactly one shelf, so all shelves line up and no step covers a book.
- A randomizer makes the books of every shelf from the address of the shelf. The same address always gives the same books.
- Babel text: 25 symbols (22 letters, space, comma, period), 410 pages in every book
- The download is about 52 KB. A slow computer gets a picture with larger pixels.

## Development

You need Node.js 22 and the latest stable Rust.

```bash
rustup toolchain install stable --target wasm32-unknown-unknown   # latest Rust, with WebAssembly
npm install
npm run dev        # builds the WebAssembly, then starts the dev server
npm run build      # production build in dist/
npm test           # unit tests of the game, in Rust
npm run test:e2e   # browser tests, in Docker
```

After a change in `game/`, run `npm run wasm`. The dev server loads the new file.

GitHub Actions compiles the WebAssembly. Every push to `main` puts the game with its WebAssembly on GitHub Pages. The repository contains no compiled file.

## Architecture

The page is only a screen, a keyboard and a mouse. The game decides everything.

```
src/
  main.ts        The page: keys, mouse, and the text above the picture
  screen.ts      The screen, in its own thread: the clock, the copies of the game, the canvas
  copy.ts        One copy of the game, in its own thread
  messages.ts    What the page, the screen and the copies tell each other
game/src/
  page.rs        The other side of src/copy.ts: all functions between TypeScript and the game
  screen.rs      What changed on the screen since the last frame
  game.rs        Walking, aiming and reading: what every key does
  player.rs      Feet and eyes of the person
  tower.rs       The flat map, and the trick that makes the stairs rise
  raycaster.rs   Follows a ray over the map, from near to far
  picture.rs     Paints the columns of the picture
  lens.rs        Looking up and down: which row of the picture shows which slope
  sight.rs       Finds the book that the eyes point at
  light.rs       Light, and the prepared colors of all paints
  shelf.rs       The book randomizer
  wood.rs        The wood of the stairs, and the shape of a baluster
  stack.rs       Pictures of the books on all floors in sight
  text.rs        Text of every page
  address.rs     Address of a book, and its seed
  random.rs      Random numbers from a seed (xoshiro128**)
  overlay.rs     HTML of the address line, the hint and the open book
  pace.rs        Size of the pixels on slow computers
```

More detail is in [SPEC.md](SPEC.md).

## License

ISC
