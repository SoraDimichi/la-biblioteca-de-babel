//! The seam between the game and the page. The other side is src/copy.ts.

use std::cell::RefCell;

use crate::screen::Screen;

// What the page does for the game.
#[link(wasm_import_module = "page")]
unsafe extern "C" {
    /// Shows some columns of a picture: one number for every pixel, column by column.
    safe fn show(
        pixels: *const u32,
        count: usize,
        first_column: usize,
        width: usize,
        height: usize,
    );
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

/// This copy of the game paints one part of the picture. Parts count from 0.
#[unsafe(no_mangle)]
extern "C" fn paint_part(part: usize, parts: usize) {
    SCREEN.with_borrow_mut(|screen| screen.part = [part, parts]);
}

/// Time is in milliseconds, and the window is in pixels of the screen.
#[unsafe(no_mangle)]
extern "C" fn frame(time: f64, width: f64, height: f64) {
    SCREEN.with_borrow_mut(|screen| {
        let frame = screen.frame(time, [width, height]);
        if let Some(html) = frame.overlay {
            overlay(html.as_ptr(), html.len());
        }
        if let Some(strip) = frame.strip {
            let [width, height] = strip.size;
            let (pixels, count) = (strip.pixels.as_ptr(), strip.pixels.len());
            show(pixels, count, strip.first_column, width, height);
        }
    });
}
