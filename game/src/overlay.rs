//! Everything above the picture, as HTML. The styles are in index.html.

use crate::address::Address;
use crate::text;

const HINT: &str = "<p class=\"hint\">click to look around &nbsp;·&nbsp; W A S D to walk &nbsp;·&nbsp; click a book to read</p>";

/// `speed` is the number of frames per second, and the size of the picture in percent.
pub fn walking(aim: Option<Address>, is_caught: bool, speed: Option<[u32; 2]>) -> String {
    let hint = if is_caught { "" } else { HINT };
    let address = aim
        .map(|address| format!("<p class=\"address\">{address}</p>"))
        .unwrap_or_default();
    let speed = speed
        .map(|[fps, size]| format!("<p class=\"speed\">{fps} fps · {size}% size</p>"))
        .unwrap_or_default();
    format!("<i class=\"dot\"></i>{hint}{address}{speed}")
}

/// An open book. `left` is the number of its left page, from 0.
pub fn reading(address: Address, left: usize) -> String {
    let seed = address.seed();
    let sheet = |number: usize| {
        let lines = text::page(seed, number).into_iter().enumerate();
        // every line is as wide as the page, in any font
        let lines = lines.map(|(n, line)| {
            format!(
                "<text y=\"{}\" textLength=\"530\">{line}</text>",
                14 + n * 19
            )
        });
        format!(
            "<section><svg viewBox=\"0 0 530 760\">{}</svg><p>{}</p></section>",
            lines.collect::<String>(),
            number + 1
        )
    };
    let foot = "<footer>A / D flip pages &nbsp;·&nbsp; Space close</footer>";
    format!(
        "<article><h1>{address}</h1>{}{}{foot}</article>",
        sheet(left),
        sheet(left + 1)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADDRESS: Address = Address {
        floor: 0,
        wall: 0,
        shelf: 0,
        book: 0,
    };

    #[test]
    fn hint_goes_away_when_the_page_has_the_mouse() {
        assert!(walking(None, false, None).contains("click to look around"));
        assert!(!walking(None, true, None).contains("click to look around"));
    }

    #[test]
    fn address_is_there_only_when_the_eyes_point_at_a_book() {
        assert!(walking(Some(ADDRESS), true, None).contains("Floor 0 · Wall 0 · Shelf 0 · Book 0"));
        assert!(!walking(None, true, None).contains("Floor"));
    }

    #[test]
    fn speed_is_there_only_on_request() {
        assert!(walking(None, true, Some([60, 64])).contains("60 fps · 64% size"));
        assert!(!walking(None, true, None).contains("fps"));
    }

    #[test]
    fn open_book_has_a_title_and_two_pages() {
        let html = reading(ADDRESS, 0);
        assert!(html.contains("<h1>Floor 0 · Wall 0 · Shelf 0 · Book 0</h1>"));
        assert!(html.contains(
            "mpcs ,hsigjpveri  atk fjfulssdqp,ollljnj,mvv mdvamqkmkfrmska ntbmskf  ,bsnfsnhbu<"
        ));
        assert_eq!(html.matches("<text").count(), 80);
        assert!(html.contains("<p>1</p>") && html.contains("<p>2</p>"));
    }
}
