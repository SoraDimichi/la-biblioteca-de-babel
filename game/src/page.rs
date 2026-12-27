//! The seam between the game and the page. The other side is src/main.ts.

use std::cell::RefCell;

use crate::game::Game;
use crate::shelf::{SIDE, WALLS};
use crate::stack::Stack;
use crate::tower::{FLOORS, Vertex};
use crate::view::{View, shaders};

// What the page does for the game. Sizes are in bytes.
#[link(wasm_import_module = "page")]
unsafe extern "C" {
    safe fn program(
        vertex: *const u8,
        vertex_size: usize,
        fragment: *const u8,
        fragment_size: usize,
    );
    safe fn mesh(vertices: *const Vertex, size: usize);
    /// Makes a stack of square pictures.
    safe fn pictures(side: usize, count: usize);
    /// Replaces `count` pictures of the stack.
    safe fn paint(side: usize, first: usize, count: usize, pixels: *const u8);
    safe fn resize(width: u32, height: u32);
    /// Draws the mesh several times.
    safe fn draw(view: *const View, size: usize, vertices: usize, copies: i32);
    safe fn overlay(html: *const u8, size: usize);
}

struct Library {
    game: Game,
    stack: Stack,
    size: [u32; 2],
    overlay: String,
    /// The page writes the name of a control here.
    inbox: [u8; 32],
}

thread_local! {
    static LIBRARY: RefCell<Library> = RefCell::new(Library {
        game: Game::new(),
        stack: Stack::new(),
        size: [0; 2],
        overlay: String::new(),
        inbox: [0; 32],
    });
}

/// Sends everything that never changes. The page calls this again after it lost the graphics card.
#[unsafe(no_mangle)]
extern "C" fn start() {
    let [vertex, fragment] = shaders();
    program(
        vertex.as_ptr(),
        vertex.len(),
        fragment.as_ptr(),
        fragment.len(),
    );
    LIBRARY.with_borrow_mut(|library| {
        let vertices = library.game.mesh.as_slice();
        mesh(vertices.as_ptr(), size_of_val(vertices));
        pictures(SIDE, FLOORS as usize * WALLS);
        library.stack = Stack::new();
        library.size = [0; 2];
    });
}

#[unsafe(no_mangle)]
extern "C" fn inbox() -> *mut u8 {
    LIBRARY.with_borrow_mut(|library| library.inbox.as_mut_ptr())
}

/// The name of the control is in the inbox. For names and values see `Game::input`.
#[unsafe(no_mangle)]
extern "C" fn input(size: usize, value: f64) {
    LIBRARY.with_borrow_mut(|library| {
        let control = str::from_utf8(&library.inbox[..size]).unwrap_or_default();
        library.game.input(control, value);
    });
}

/// Time is in milliseconds, the window is in CSS pixels, and `density` is the number of screen pixels in one of them.
#[unsafe(no_mangle)]
extern "C" fn frame(time: f64, width: f64, height: f64, density: f64) {
    LIBRARY.with_borrow_mut(|library| library.frame(time, width, height, density));
}

impl Library {
    fn frame(&mut self, time: f64, width: f64, height: f64, density: f64) {
        self.game.step(time);
        let html = self.game.overlay();
        if html != self.overlay {
            overlay(html.as_ptr(), html.len());
            self.overlay = html;
        }
        // an open book covers the picture
        if self.game.is_reading() {
            return;
        }
        let scale = density.min(2.0) * self.game.pace.scale;
        let size = [width, height].map(|side| (side * scale).round().max(1.0) as u32);
        if size != self.size {
            resize(size[0], size[1]);
            self.size = size;
        }
        let places = self.stack.follow(self.game.player.floor);
        if !places.is_empty() {
            paint(
                SIDE,
                places.start * WALLS,
                places.len() * WALLS,
                self.stack.pixels(places).as_ptr(),
            );
        }
        let view = self.game.view(width / height);
        draw(
            &raw const view,
            size_of::<View>(),
            self.game.mesh.len(),
            FLOORS,
        );
    }
}
