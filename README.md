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

## How it works

The page is only a screen, a keyboard and a mouse. The game is Rust without dependencies, compiled to WebAssembly. It does everything else, also every pixel. The whole download is about 52 KB.

The game runs in up to 16 copies, each in its own thread. All copies play the same turns, so all of them always see the same. Every copy paints only its own strip of the picture.

```mermaid
flowchart BT
    page["<b>Page</b> · main.ts<br/>keys, mouse, text above the picture"]
    screen["<b>Screen</b> · screen.ts<br/>clock and canvas"]

    subgraph copies["Up to 16 copies of the game · copy.ts and Rust"]
        direction LR
        game["<b>Game</b><br/>walk, aim, read"]
        view(["<b>View</b><br/>where the eyes are,<br/>where they look"])
        lens["<b>Lens</b><br/>which lines make<br/>the picture"]
        raycaster["<b>Raycaster</b><br/>one ray for every line,<br/>over a flat map"]
        brush["<b>Brush</b><br/>paints what<br/>the ray meets"]
        stack[("<b>Stack</b><br/>books, wood<br/>and light")]
        game --> view --> lens --> raycaster --> brush
        stack --> brush
    end

    page -- "controls" --> screen
    screen -- "text" --> page
    screen -- "at every refresh: one turn, the same for all" --> copies
    copies -- "from every copy: its strip of the picture" --> screen
```

1. The page tells the screen about every key and every move of the mouse.
2. At every refresh, the screen gives all copies the same turn: the time and the new controls.
3. In every copy, the game takes one step. The result is a view: where the eyes are, and where they look.
4. The lens knows which lines make the picture. For every line, one ray goes over the flat map, from near to far. The brush paints what the ray meets.
5. When all copies have answered, the screen puts their strips on the canvas. So a picture never has parts of two turns.

```
src/
  main.ts        The page: keys, mouse, and the text above the picture
  screen.ts      The clock, the copies of the game, and the canvas
  copy.ts        One copy of the game
  messages.ts    What they tell each other

game/src/        The border to the page
  page.rs        The other side of src/copy.ts: all functions between TypeScript and Rust
  screen.rs      What is new on the screen after a turn
  pace.rs        Larger pixels for slow computers, and the frames per second

                 The game
  game.rs        What every key does: walk, aim, read
  player.rs      The feet and the eyes of the person
  sight.rs       The book that the eyes point at
  overlay.rs     The HTML above the picture

                 The picture
  view.rs        Where the eyes are and where they look: from the game to the picture
  picture.rs     Puts the lines together
  lens.rs        Looking up and down: the lines, and which row shows which slope
  raycaster.rs   Follows a ray over the map, from near to far
  brush.rs       Paints what a ray meets
  light.rs       The light, and the prepared colors of all paints
  stack.rs       The painted books of all floors in sight

                 The library
  tower.rs       The flat map, and the trick that makes the stairs rise
  shelf.rs       The books of a shelf: a randomizer
  wood.rs        The wood of the stairs, and the shape of a baluster
  address.rs     The address of a book, and its seed
  text.rs        The text of every page
  random.rs      Random numbers from a seed (xoshiro128**)
```

More detail is in [SPEC.md](SPEC.md).

## The library

- The only light is just behind your eyes. Far things are black.
- The stairs are dark wood, like in an old private library: open steps, turned balusters and one curved handrail. They wind up around a round shaft, like in a lighthouse. In front of every bookcase they climb exactly one shelf, so all shelves line up and no step covers a book.
- A randomizer makes the books of every shelf from the address of the shelf. The same address always gives the same books.
- Babel text: 25 symbols (22 letters, space, comma, period), 410 pages in every book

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

GitHub Actions compiles the WebAssembly. The repository contains no compiled file. After a push to `main`, all tests run. When they pass, exactly the tested build goes to GitHub Pages.

## License

ISC
