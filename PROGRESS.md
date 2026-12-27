# Progress Tracker

## Current Milestone: COMPLETE (v3: Rust, 2.5D and the new look)

## v3: Rust, WebAssembly and the New Look
The game is a 2.5D raycaster in Rust. The page only sends keys, mouse and time.

### Completed
- **2.5D:** a flat map, one ray for every column of the picture, no 3D models, no graphics card
- **Spiral:** the height of the stairs follows from the angle around the shaft
- **New look:** light from behind the eyes, books from a randomizer, curved stairs like in a lighthouse
- **Stairs:** dark wood, open steps, turned balusters and one curved handrail
- **Shelves:** all boards line up around the tower, and no step covers a book
- **Rust:** everything is in `game/`, also every pixel
- **Looking up and down** as far as 66 degrees. Up to 27 degrees the picture slides, further it also tilts
- **Speed:** up to 16 copies of the game paint the picture together. A slow computer gets larger pixels, and smaller ones again when it has time
- **Frames per second** at the top left
- **GitHub Actions** compiles the game once, tests this build, and publishes exactly this build

### Fixed
- The left arrow key turns left, and the right arrow key turns right
- No key stays down after the window loses focus
- Both pages of an open book fit into a narrow window
- The page shows a message when the game cannot open or stops

### Verification
- `npm test` — PASS (80 tests)
- `npm run build` — PASS (WebAssembly 49 KB, page 3 KB, both compressed)
- `npm run test:e2e` — PASS (15 tests)
- In Chrome on a desktop computer (12 cores, screen with 1920 x 1080 pixels and 143 Hz): 144 frames per second, and no picture of 1,403 was late. With all cores busy with other programs: 144 frames per second, and less than 1% of the pictures were late. When the eyes look down as far as possible: 144, and 107 to 142 with all cores busy. Without copies, the same game reached 77 to 113 in a normal view.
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
