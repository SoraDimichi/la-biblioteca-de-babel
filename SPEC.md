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
| Stairs | They wind up like in a lighthouse, all the time and without a flat part. The shaft in the middle is round. Every step is one open board, and it is 0.2 m higher than the one before it. Between two steps there is only air. Two stairs wind around the same shaft, one above the other, so they are steep: one lap goes up two floors. The two stairs never meet. A person walks along every second floor, and reads the books of the other floors from across the shaft. |
| Shelves | All boards are horizontal. They are at the same heights around the whole tower, so no corner shows a break. A shelf is 1 m high. |
| Stairs and shelves | Every wall has two bookcases side by side. In front of one bookcase the stairs climb exactly one shelf. The wall behind these steps is plain wood. The first shelf with books starts where the steps end. So the stairs never cover a book. |
| Wood of the stairs | Dark walnut in large pixels, like in an old private library. It is darker than the bookcases. The edge of every step is a little brighter. |
| Railing | A slim handrail in one curve around the shaft, 1.05 m high, with a thin bright line on its top. One turned baluster stands in the middle of every step. |
| Aimed book | Brighter than the others, with a thin pale frame |
| Text on the screen | A dot in the middle, the address of the aimed book, a hint until the mouse is locked, and the frames per second at the top left |
| Open book | Two pages on old paper, with page numbers. It covers the full screen, and both pages fit into every window. |

## 2.5D

The game is a raycaster on a flat map. It has no 3D models, no triangles and no 3D camera, and it does not use the graphics card.

- **Map:** a hexagon of walls with a round shaft in the middle. No height is in the map.
- **One ray for every column of the picture.** The ray goes over the map from near to far. Everything that it meets fills rows of this column.
- **The spiral is a trick.** The height of the stairs follows from the angle around the middle. When you walk around the shaft, the floor under you rises. Everything repeats with every floor, so one map is enough for a tower without end.
- **Up and down, the picture slides.** Up to 27 degrees it only slides, and upright lines stay upright.
- **Further up or down, the picture also tilts.** Upright lines run together, and every ray paints a slanted line in place of a column. This is a trick with the finished lines: the map stays flat, and one ray is still enough for one line. The eyes look up and down as far as 66 degrees. Then the lower edge of the picture shows the place just in front of the feet.
- **The balusters are flat pictures.** They always face the eyes.
- **Light:** every paint has a prepared color for 1024 levels of brightness.

## Architecture

[How it works](README.md#how-it-works) shows all parts and the way of a picture. These are the rules behind it:

- **The page knows no rule of the game.** After the first error it stops all threads and shows the reason.
- **All copies are equal.** They get the same times and the same controls in the same order, so they always have the same state. They never have to talk to each other.
- **A line needs nobody else.** A raycaster paints every line alone, so a copy can paint only its own strip. In a tilted picture, it paints all lines that cross its strip.
- **Only a view goes from the game to the picture.** The game does not know how a picture is made, and the picture does not know about keys or time. Both know the library.
- **The raycaster does not paint.** It tells a `Painter` what the ray meets. There are two painters: the brush paints a line of the picture (`brush.rs`), and the sight finds the aimed book (`sight.rs`).
- **The screen gets only what is new.** `Screen` (`screen.rs`) compares every turn with the last one. Unit tests run all of this without a page.

TypeScript and Rust meet in two files: `src/copy.ts` and `game/src/page.rs`.

| TypeScript calls the game | Meaning |
|---------------------------|---------|
| `paint_part(part, parts)` | This copy paints one part of the picture |
| `input(size, value)` | A control changed: a key, the mouse, or the size of the window. The name of the control is at the address from `inbox()`. |
| `frame(time)` | Move the game on to this time and show it |

| The game calls TypeScript | Meaning |
|---------------------------|---------|
| `show` | Show some columns of the picture |
| `overlay` | Replace the HTML above the picture |

All pointers and sizes are plain numbers. No code generator and no extra package is necessary.

## Rules that must stay

1. **The game is 2.5D.** It stays a raycaster on a flat map. 3D models and a 3D camera are not allowed. When a wish looks impossible in 2.5D, find a mathematical trick. A test checks that no script of the game uses WebGL or WebGPU.
2. **One address is one book.** Floor, wall, shelf and book give the seed of the text and of the look. The text of every page is the same as in the first version of the game. A test compares it with old pages.
3. **The aimed book is the visible book.** The aim uses the same rays as the picture. Steps and the handrail hide books. The thin balusters do not. Books more than 12 m away are out of reach. But a person can read every book from some place.
4. **The feet stay on the steps.** The height of the eyes follows the stairs. The difference to the real step is about half a step or less.
5. **An open book stops the walk.** While a book is open, the person does not walk and does not turn.
6. **The stairs cover no book.** The stairs climb exactly one shelf in front of one bookcase, and there is only plain wood behind them.

## Speed

- Up to 16 copies of the game paint the picture together, one for every processor core. In a normal view 8 are enough. A tilted picture is more work, and there 16 are faster.
- A line in a tilted picture is at most 1.5 columns wide. It looks the same as lines of 1 column and saves a quarter of the work. Lines of 2 columns have rough edges.
- A new turn starts at every refresh of the screen, also when the last picture is late. A late picture is still shown, and the next one waits for the next refresh. From then on there is one picture in reserve, until nobody moves. So one short delay costs one refresh and not more.
- The strips use the same memory again and again. New memory for every strip is 1 GB in a second, and the browser stops the game when it cleans that up.
- Things come from near to far, and every row of a column gets paint only once. When a column is full, its ray ends.
- When nothing changes, the game paints nothing.
- A lap goes up or down two floors. The game paints the books of the next lap in advance, one shelf in a frame.
- One pixel of the picture is one pixel of the screen. A picture has at most 4 million pixels. On a larger screen, one pixel of the picture covers 2 x 2 pixels of the screen.
- The game measures the frames of every second. When a normal frame takes more than 24 ms, the pixels of the picture get larger, at most 4 x 4 pixels of the screen. After some good seconds the game tries smaller pixels again. When even the largest pixels are slow, it looks for the smallest pixels that are not slower.

## Tests

| Command | What it checks |
|---------|----------------|
| `npm test` | The rules of the game and the picture, in Rust, without a browser. Two tests check the raycaster: tiny steps through the mathematical tower check the rays, and lines of sight check every pixel. Another test compares the strips of several copies with the picture of one copy. |
| `npm run test:e2e` | The page in a real browser: picture on the screen, no WebGL, frame around the aimed book, window size, scaled screen, keys, mouse, an open book, frames per second, error messages |

## Build and publish

GitHub Actions compiles the game to WebAssembly with `cargo build --target wasm32-unknown-unknown`. Vite puts the compiled file next to the page. This happens only once: the browser tests check this build, and after a push to `main` exactly this build goes to GitHub Pages. When a test fails, the old version stays online.
