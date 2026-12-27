//! The seam between the game and the page. The other side is src/main.ts.

use std::cell::RefCell;

use crate::screen::{Frame, Screen};
use crate::shelf::{HIGH, WALL_BYTES, WALLS, WIDE};
use crate::stack::FLOORS;
use crate::tower::Vertex;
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
    /// Makes a stack of pictures.
    safe fn pictures(width: usize, height: usize, count: usize);
    /// Replaces `count` pictures of the stack.
    safe fn paint(width: usize, height: usize, first: usize, count: usize, pixels: *const u8);
    safe fn resize(width: u32, height: u32);
    /// Draws the mesh several times.
    safe fn draw(view: *const View, size: usize, vertices: usize, copies: i32);
    safe fn overlay(html: *const u8, size: usize);
}

/// The page reads a vertex as two groups of three numbers.
const _: () = assert!(size_of::<Vertex>() == 24);

thread_local! {
    static SCREEN: RefCell<Screen> = RefCell::new(Screen::new());
    /// The page writes the name of a control here.
    static INBOX: RefCell<[u8; 32]> = const { RefCell::new([0; 32]) };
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
    pictures(WIDE, HIGH, FLOORS as usize * WALLS);
    SCREEN.with_borrow_mut(|screen| {
        mesh(
            screen.game.mesh.as_ptr(),
            size_of_val(screen.game.mesh.as_slice()),
        );
        screen.forget_pictures();
    });
}

#[unsafe(no_mangle)]
extern "C" fn inbox() -> *mut u8 {
    INBOX.with_borrow_mut(|inbox| inbox.as_mut_ptr())
}

/// The name of the control is in the inbox. For names and values see `Game::input`.
#[unsafe(no_mangle)]
extern "C" fn input(size: usize, value: f64) {
    let inbox = INBOX.with_borrow(|inbox| *inbox);
    let control = str::from_utf8(&inbox[..size]).unwrap_or_default();
    SCREEN.with_borrow_mut(|screen| screen.game.input(control, value));
}

/// For the numbers see `Screen::frame`.
#[unsafe(no_mangle)]
extern "C" fn frame(time: f64, width: f64, height: f64, density: f64) {
    SCREEN.with_borrow_mut(|screen| {
        let vertices = screen.game.mesh.len();
        let Frame {
            overlay: html,
            size,
            pictures,
            view,
        } = screen.frame(time, [width, height], density);
        if let Some(html) = html {
            overlay(html.as_ptr(), html.len());
        }
        if let Some([width, height]) = size {
            resize(width, height);
        }
        if let Some((first, pixels)) = pictures {
            paint(
                WIDE,
                HIGH,
                first,
                pixels.len() / WALL_BYTES,
                pixels.as_ptr(),
            );
        }
        if let Some(view) = view {
            draw(&raw const view, size_of::<View>(), vertices, FLOORS);
        }
    });
}
