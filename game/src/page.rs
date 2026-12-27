//! The seam between the game and the page. The other side is src/main.ts.

use std::cell::RefCell;

use crate::screen::{Frame, Screen};

// What the page does for the game.
#[link(wasm_import_module = "page")]
unsafe extern "C" {
    safe fn resize(width: usize, height: usize);
    /// Shows the picture: one number for every pixel, column by column.
    safe fn show(pixels: *const u32);
    /// Replaces the HTML above the picture. The size is in bytes.
    safe fn overlay(html: *const u8, size: usize);
}

thread_local! {
    static SCREEN: RefCell<Screen> = RefCell::new(Screen::new());
    /// The page writes the name of a control here.
    static INBOX: RefCell<[u8; 32]> = const { RefCell::new([0; 32]) };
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

/// Time is in milliseconds, and the window is in pixels of the screen.
#[unsafe(no_mangle)]
extern "C" fn frame(time: f64, width: f64, height: f64) {
    SCREEN.with_borrow_mut(|screen| {
        let Frame {
            overlay: html,
            size,
            pixels,
        } = screen.frame(time, [width, height]);
        if let Some(html) = html {
            overlay(html.as_ptr(), html.len());
        }
        if let Some([width, height]) = size {
            resize(width, height);
        }
        if let Some(pixels) = pixels {
            show(pixels.as_ptr());
        }
    });
}
