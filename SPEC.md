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
| Books | They look like a bookshelf made of large pixels. A randomizer makes 35 books for every shelf: width, height, color, shade and label. Two books side by side never have the same color. |
| Stairs | They wind up like in a lighthouse, all the time and without a flat part. The shaft in the middle is round. From below, the stairs are one smooth slope. A step is 0.2 m high. Two stairs wind around the same shaft, one above the other, so they are steep: one lap goes up two floors. The two stairs never meet. A person walks along every second floor, and reads the books of the other floors from across the shaft. |
| Shelves | All boards are horizontal. They are at the same heights around the whole tower, so no corner shows a break. A shelf is 1 m high. |
| Stairs and shelves | Every wall has two bookcases side by side. In front of one bookcase the stairs climb exactly one shelf. The wall behind these steps is plain wood. The first shelf with books starts where the steps end. So the stairs never cover a book. |
| Railing | A wooden handrail in one curve around the shaft, 1.05 m high. One thin iron bar stands on every step. |
| Aimed book | Brighter than the others, with a thin pale frame |
| Text on the screen | A dot in the middle, the address of the aimed book, and a hint until the mouse is locked |
| Open book | Two pages on old paper, with page numbers. It covers the full screen, and both pages fit into every window. |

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

Inside the game, only `page.rs` knows the page. `Game` (`game/src/game.rs`) has the rules. `Screen` (`game/src/screen.rs`) compares the game with the last frame and gives a `Frame`: only the things that changed. Unit tests run both without a page.

## Rules that must stay

1. **One address is one book.** Floor, wall, shelf and book give the seed of the text and of the look. The text of every page is the same as in the first version of the game. A test compares it with old pages.
2. **The aimed book is the visible book.** The game sends a ray from the eyes through the same triangles that it draws. Steps hide books. The thin railing does not. Books more than 12 m away are out of reach.
3. **The feet stay on the steps.** The height of the eyes follows the stairs. The difference to the real step is about half a step or less.
4. **An open book stops the walk.** While a book is open, the person does not walk and does not turn.
5. **The stairs cover no book.** The stairs climb exactly one shelf in front of one bookcase, and there is only plain wood behind them.

## Speed

- The game draws 21 floors: the current floor, 10 above and 10 below. More floors do not change the picture, because they are black.
- When the floor changes, the game paints only the books of the floors that came into sight.
- The game measures the frames of every second. When a normal frame takes more than 24 ms, it draws fewer pixels. After some good seconds it tries more pixels again. When fewer pixels do not help, it goes back to the full picture.

## Tests

| Command | What it checks |
|---------|----------------|
| `npm test` | The rules of the game and the content of a frame, in Rust, without a browser |
| `npm run test:e2e` | The page in a real browser: picture, frame around the aimed book, window size, keys, mouse, an open book, a lost graphics card, error messages |

## Build and publish

GitHub Actions compiles the game to WebAssembly with `cargo build --target wasm32-unknown-unknown`. Vite puts the compiled file next to the page. A push to `main` publishes the result on GitHub Pages.
