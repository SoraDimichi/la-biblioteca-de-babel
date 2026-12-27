# Progress Tracker

## Current Milestone: COMPLETE (v3: Rust, 2.5D and the new look)

## v3: Rust, WebAssembly and the New Look
The game is a 2.5D raycaster in Rust. The page only shows the picture and sends keys and mouse.

### Completed
- **2.5D:** a flat map, one ray for every column of the picture, no 3D models, no graphics card
- **Spiral:** the height of the stairs follows from the angle around the shaft
- **New look:** light from behind the eyes, books from a randomizer, curved stairs like in a lighthouse
- **Stone:** old dark steps, and a parapet with a golden inscription in Phoenician letters
- **Shelves:** all boards line up around the tower, and no step covers a book
- **Rust:** everything is in `game/`, also every pixel
- **Speed:** a slow computer gets larger pixels, and smaller ones again when it has time
- **GitHub Actions** compiles the WebAssembly and publishes it with the game

### Fixed
- The left arrow key turns left, and the right arrow key turns right
- No key stays down after the window loses focus
- Both pages of an open book fit into a narrow window
- The page shows a message when the game cannot open or stops

### Verification
- `npm test` — PASS (73 tests)
- `npm run build` — PASS (WebAssembly 47 KB, page 2 KB, both compressed)
- `npm run test:e2e` — PASS (13 tests)
- One picture of 1920 x 1080 pixels takes about 6 ms in WebAssembly, on one core of a desktop computer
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
