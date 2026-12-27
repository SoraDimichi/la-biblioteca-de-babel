# Progress Tracker

## Current Milestone: COMPLETE (v3: Rust and the new look)

## v3: Rust, WebAssembly and the New Look
The logic of the game is now Rust. The page only shows the picture and sends keys and mouse.

### Completed
- **New look:** light from behind the eyes, books from a randomizer, curved stairs like in a lighthouse, railing
- **Shelves:** all boards line up around the tower, and the stairs never cover a book
- **Rust:** walking, aiming, books, text, shape of the tower, shaders and page texts are in `game/`
- **WebGL 2** instead of Canvas2D. A slow computer gets a smaller picture, and a larger one again when it has time
- **GitHub Actions** compiles the WebAssembly and publishes it with the game

### Fixed
- The left arrow key turns left, and the right arrow key turns right
- No key stays down after the window loses focus
- Both pages of an open book fit into a narrow window
- The page shows a message when the game cannot open or stops

### Verification
- `npm test` — PASS (72 tests)
- `npm run build` — PASS (WebAssembly 36 KB, page 3 KB, both compressed)
- `npm run test:e2e` — PASS (11 tests)
- 5,000 random pages are the same as in v2

## v2: First-Person Mode 7 Spiral Staircase
Complete rewrite from top-down isometric to first-person pseudo-3D.

### Completed
- **Milestone 1:** Pure Canvas2D at 320x200 logical resolution, scaled to fit
- **Milestone 2:** Mode 7 floor/ceiling with scanline perspective and distance fog
- **Milestone 3:** Player movement along spiral with head bob
- **Milestone 4:** Outer wall rendering with 5 shelves and colored book spines
- **Milestone 5:** Void/abyss rendering with railing, distant light specs
- **Milestone 6:** Book selection and full-screen Babel text viewer
- **Milestone 7:** HUD with floor/step display, F3 perf monitor

### Verification
- `npx tsc --noEmit` — PASS
- `npx vitest run` — PASS (19 tests)
- `npx vite build` — PASS (12KB bundle, no dependencies)
