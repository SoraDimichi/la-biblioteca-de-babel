# La Biblioteca de Babel: Game Specification v3

## Goal

A 2.5D first-person walk inside the Library of Babel by Jorge Luis Borges. The tower has no top and no bottom. Every wall is full of books. You walk, you pick a book, and you read it.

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
| Stone | Everything about the stairs is old, dark stone in large pixels, like in an ancient secret library. The front edge of every step is worn and a little brighter. |
| Parapet | A solid stone parapet follows the stairs around the shaft in one curve. Its top is 1.14 m above the stairs. |
| Inscription | Old golden letters wind up the parapet, two beside every bookcase. They are Phoenician letters, the ancestors of ours. That alphabet has 22 letters, like the alphabet of the Library. They say "la biblioteca de babel" from right to left, as the Phoenicians wrote. |
| Aimed book | Brighter than the others, with a thin pale frame |
| Text on the screen | A dot in the middle, the address of the aimed book, and a hint until the mouse is locked |
| Open book | Two pages on old paper, with page numbers. It covers the full screen, and both pages fit into every window. |

## 2.5D

The game is a raycaster on a flat map. It has no 3D models, no triangles and no 3D camera, and it does not use the graphics card.

- **Map:** a hexagon of walls with a round shaft in the middle. No height is in the map.
- **One ray for every column of the picture.** The ray goes over the map from near to far. Everything that it meets fills rows of this column.
- **The spiral is a trick.** The height of the stairs follows from the angle around the middle. When you walk around the shaft, the floor under you rises. Everything repeats with every floor, so one map is enough for a tower without end.
- **Up and down, the picture slides.** Upright lines always stay upright.
- **Light:** every paint has a prepared color for 1024 levels of brightness.

## Architecture

The page is only a screen, a keyboard and a mouse. The game is WebAssembly, and it does everything, also every pixel. The page contains no rule of the game.

The two sides meet in two files: `src/main.ts` (the page) and `game/src/page.rs` (the game).

| The page calls the game | Meaning |
|-------------------------|---------|
| `input(size, value)` | A control changed. The page writes the name of the control to the address from `inbox()` first. |
| `frame(time, width, height)` | Move the game on to this time and show it |

| The game calls the page | Meaning |
|-------------------------|---------|
| `show` | Show the pixels of the picture, column by column |
| `resize` | Change the size of the picture |
| `overlay` | Replace the HTML above the picture |

All pointers and sizes are plain numbers. No code generator and no extra package is necessary.

Inside the game, only `page.rs` knows the page. `Game` (`game/src/game.rs`) has the rules. `Raycaster` (`game/src/raycaster.rs`) follows a ray and tells a painter what the ray meets. There are two painters: one paints a column of the picture (`picture.rs`), and one finds the aimed book (`sight.rs`). `Screen` (`game/src/screen.rs`) compares the game with the last frame and gives a `Frame`: only the things that changed. Unit tests run all of this without a page.

## Rules that must stay

1. **The game is 2.5D.** It stays a raycaster on a flat map. 3D models and a 3D camera are not allowed. When a wish looks impossible in 2.5D, find a mathematical trick. A test checks that the page never asks for a 3D context.
2. **One address is one book.** Floor, wall, shelf and book give the seed of the text and of the look. The text of every page is the same as in the first version of the game. A test compares it with old pages.
3. **The aimed book is the visible book.** The aim uses the same rays as the picture. The stone hides books. Books more than 12 m away are out of reach. But a person can read every book from some place.
4. **The feet stay on the steps.** The height of the eyes follows the stairs. The difference to the real step is about half a step or less.
5. **An open book stops the walk.** While a book is open, the person does not walk and does not turn.
6. **The stairs cover no book.** The stairs climb exactly one shelf in front of one bookcase, and there is only plain wood behind them.

## Speed

- Things come from near to far, and every row of a column gets paint only once. When a column is full, its ray ends.
- When nothing changes, the game paints nothing.
- When the floor changes, the game paints only the books of the floors that came into sight.
- One pixel of the picture is one pixel of the screen. A picture has at most 4 million pixels. On a larger screen, one pixel of the picture covers 2 x 2 pixels of the screen.
- The game measures the frames of every second. When a normal frame takes more than 24 ms, the pixels of the picture get larger, at most 4 x 4 pixels of the screen. After some good seconds the game tries smaller pixels again. When even the largest pixels are slow, it looks for the smallest pixels that are not slower.

## Tests

| Command | What it checks |
|---------|----------------|
| `npm test` | The rules of the game and the picture, in Rust, without a browser. Two tests check the raycaster: tiny steps through the mathematical tower check the rays, and lines of sight check every pixel. |
| `npm run test:e2e` | The page in a real browser: picture on the screen, no 3D context, frame around the aimed book, window size, scaled screen, keys, mouse, an open book, error messages |

## Build and publish

GitHub Actions compiles the game to WebAssembly with `cargo build --target wasm32-unknown-unknown`. Vite puts the compiled file next to the page. A push to `main` publishes the result on GitHub Pages.
