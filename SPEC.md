# La Biblioteca de Babel: Game Specification v3

## Goal

A first-person walk inside the Library of Babel by Jorge Luis Borges. The tower has no top and no bottom. Every wall is full of books. You walk, you pick a book, and you read it.

The game is quiet, very simple and beautiful. It is fast on every computer.

## From the story (Borges, 1941)

- Hexagonal rooms around an air shaft
- 5 shelves on every wall, 35 books on every shelf
- 410 pages in every book, 40 lines on every page, 80 characters in every line
- 25 symbols: 22 letters (a to v), space, comma, period
- Stairs between the floors

## The look

| Part | Rule |
|------|------|
| Light | The only light is 0.3 m behind the eyes. Far things are black. The game shows no lamp and no hand. |
| Books | A wall is a picture of 80 x 80 large pixels. A randomizer makes 35 books for every shelf: width, height, color, shade and label. Two books side by side never have the same color. |
| Walkway | Six flat platforms around the shaft, 1.8 m wide. Every corner has stairs with 5 risers. One lap goes up one floor, which is 5 m. |
| Railing | Wood and iron, 1.05 m high, around the shaft |
| Aimed book | Brighter than the others, with a thin pale frame |
| Text on the screen | A dot in the middle, the address of the aimed book, and a hint until the mouse is locked |
| Open book | Two pages on old paper, with page numbers. It covers the full screen. |

## Architecture

The page is only a screen, a keyboard and a mouse. The game is WebAssembly, and it decides everything. The page contains no rule of the game.

The two sides meet in two files: `src/main.ts` (the page) and `game/src/page.rs` (the game).

| The page calls the game | Meaning |
|-------------------------|---------|
| `start()` | Send everything that never changes. The page calls it again after the browser lost the graphics card. |
| `input(size, value)` | A control changed. The page writes the name of the control to the address from `inbox()` first. |
| `frame(time, width, height, density)` | Move the game on to this time and draw it |

| The game calls the page | Meaning |
|-------------------------|---------|
| `program` | Compile the two shaders |
| `mesh` | Store the triangles of one floor |
| `pictures` | Make an empty stack of wall pictures |
| `paint` | Replace some pictures of the stack |
| `resize` | Change the size of the picture |
| `draw` | Draw the mesh once for every floor in sight |
| `overlay` | Replace the HTML above the picture |

All pointers and sizes are plain numbers. No code generator and no extra package is necessary.

Inside the game, `Game` (`game/src/game.rs`) knows nothing about the browser. Unit tests run it without a page.

## Rules that must stay

1. **One address is one book.** Floor, wall, shelf and book give the seed of the text and of the look. The text of every page is the same as in the first version of the game. A test compares it with old pages.
2. **The aimed book is the visible book.** The game sends a ray from the eyes through the same triangles that it draws. Platforms and stairs hide books. The thin railing does not. Books more than 12 m away are out of reach.
3. **A step up is a step up.** The height of the feet follows the stairs. It never differs from a step by more than one riser.
4. **Reading is rest.** While a book is open, the person does not walk and does not turn.

## Speed

- The game draws 21 floors: the current floor, 10 above and 10 below. More floors do not change the picture, because they are black.
- A change of the floor repaints the pictures of one floor only.
- When a normal frame takes more than 24 ms, the game draws fewer pixels. When fewer pixels do not help, it goes back to the full picture.

## Tests

| Command | What it checks |
|---------|----------------|
| `npm test` | All rules of the game, in Rust, without a browser |
| `npm run test:e2e` | The page in a real browser: picture, keys, mouse, an open book, a lost graphics card |

## Build and publish

GitHub Actions compiles the game to WebAssembly with `cargo build --target wasm32-unknown-unknown`. Vite puts the compiled file next to the page. A push to `main` publishes the result on GitHub Pages.
