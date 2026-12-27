# La Biblioteca de Babel

A first-person exploration game inside Jorge Luis Borges' [Library of Babel](https://en.wikipedia.org/wiki/The_Library_of_Babel) — an infinite hexagonal tower where every possible book exists.

**[Play it here](https://soradimichi.github.io/la-biblioteca-de-babel/)**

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
| **F3** | Show the speed |

## Technical

- The game is Rust, compiled to WebAssembly. It has no dependencies.
- The page is one TypeScript file. It sends keys, mouse and time to the game, and it draws with WebGL 2.
- The only light is just behind your eyes. Far things are black.
- The stairs wind up around a round shaft, like in a lighthouse. In front of every bookcase they climb exactly one shelf, so all shelves line up and the stairs never cover a book.
- A randomizer makes the books of every shelf from the address of the shelf. The same address always gives the same books.
- Babel text: 25 symbols (22 letters, space, comma, period), 410 pages in every book
- The download is about 39 KB. A slow computer gets a picture with fewer pixels.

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
src/main.ts      The page: WebGL calls, HTML, keys and mouse
game/src/
  page.rs        The other side of src/main.ts: all functions between the page and the game
  screen.rs      What changed on the screen since the last frame
  game.rs        Walking, aiming and reading: what every key does
  player.rs      Feet and eyes of the person
  tower.rs       Shape of the tower, height of the stairs, walls, and what the eyes point at
  shelf.rs       The book randomizer
  stack.rs       Pictures of the books on all floors in sight
  text.rs        Text of every page
  address.rs     Address of a book, and its seed
  random.rs      Random numbers from a seed (xoshiro128**)
  overlay.rs     HTML of the address line, the hint and the open book
  view.rs        Numbers for the shaders
  tower.vert     Vertex shader
  tower.frag     Fragment shader: light and colors
  pace.rs        Size of the picture on slow computers
```

More detail is in [SPEC.md](SPEC.md).

## License

ISC
