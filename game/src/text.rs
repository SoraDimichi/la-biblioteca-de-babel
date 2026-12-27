//! The text of every page of every book.

use crate::address::hash;
use crate::random::SeededRandom;

pub const PAGES: usize = 410;
const LINES: usize = 40;
const CHARS: usize = 80;
const ALPHABET: &[u8; 25] = b"abcdefghijklmnopqrstuv ,.";

/// The 40 lines of one page.
pub fn page(book_seed: u32, page: usize) -> Vec<String> {
    let mut random = SeededRandom::new(hash(i64::from(book_seed), page));
    let mut line = || {
        (0..CHARS)
            .map(|_| char::from(random.one(ALPHABET)))
            .collect()
    };
    (0..LINES).map(|_| line()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::Address;

    #[test]
    fn pages_keep_the_old_text() {
        // first and last lines from the first version of the game, which was written in TypeScript
        let old = [
            (
                (0, 0, 0, 0),
                0,
                "mpcs ,hsigjpveri  atk fjfulssdqp,ollljnj,mvv mdvamqkmkfrmska ntbmskf  ,bsnfsnhbu",
                "jd.,mdmkocd,aqrjkbv v qampmrabqurnd.up.mgasmknon jutnfdmplsjvvh.nchkvvbsi i,nils",
            ),
            (
                (0, 3, 2, 17),
                1,
                "dlusrrfuluam.kttouful,ckh,orrrgoev .jdrgktlvksnmmojsrk, ss.adh.ssthoqkuj cafgqdp",
                " lp,do.njlnqqgqdseavjaupte iov qldrqljnvvsfqm,opaak  hv.smo.gqd,ecn ,s qgl vihlp",
            ),
            (
                (-120, 2, 3, 9),
                409,
                "cqephsrsgohrrflo.m  gcpvsrvrnh.ukrop.dpgho,cidnkqeu.qhnslpdmeqdfoiolppjmkncc,taq",
                "ispjttvqqdhrdnfstrpjrhsksdit mhrcveaekldl bfpfkdfpddbeddcbttlhh.jgdljsoirbqrekao",
            ),
        ];
        for ((floor, wall, shelf, book), number, first, last) in old {
            let lines = page(
                Address {
                    floor,
                    wall,
                    shelf,
                    book,
                }
                .seed(),
                number,
            );
            assert_eq!((lines[0].as_str(), lines[39].as_str()), (first, last));
        }
    }

    #[test]
    fn page_is_40_lines_of_80_characters() {
        assert_eq!(
            page(100, 5).iter().map(String::len).collect::<Vec<_>>(),
            [80; 40]
        );
    }
}
