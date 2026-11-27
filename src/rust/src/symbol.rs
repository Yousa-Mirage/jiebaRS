//! Symbol preprocessing for workers created with `symbol = FALSE`.
//!
//! Every character outside the Unicode general categories Letter (`L`),
//! Mark (`M`), and Number (`N`) is replaced with one ASCII space.

use std::borrow::Cow;

use rayon::prelude::*;
use unicode_general_category::{GeneralCategory, get_general_category};

use crate::parallel;

/// Whether `c` belongs to a Letter, Mark, or Number general category.
#[inline]
fn is_word_char(c: char) -> bool {
    // Fast paths for the characters that dominate Chinese and English text.
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    // Every code point in the CJK Unified Ideographs block is assigned as
    // `Lo` since Unicode 14.
    if ('\u{4E00}'..='\u{9FFF}').contains(&c) {
        return true;
    }

    matches!(
        get_general_category(c),
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
            | GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
            | GeneralCategory::DecimalNumber
            | GeneralCategory::LetterNumber
            | GeneralCategory::OtherNumber
    )
}

/// Replace each non-letter, non-mark, non-number character with a space.
pub fn strip_symbols(text: &str) -> Cow<'_, str> {
    let Some(first) = text.find(|c: char| !is_word_char(c)) else {
        return Cow::Borrowed(text);
    };

    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..first]);
    out.extend(
        text[first..]
            .chars()
            .map(|c| if is_word_char(c) { c } else { ' ' }),
    );
    Cow::Owned(out)
}

/// Apply [`strip_symbols`] to each text in parallel unless symbols are kept.
pub fn prepare_texts<'a>(texts: &[&'a str], keep_symbols: bool) -> Vec<Cow<'a, str>> {
    if keep_symbols {
        texts.iter().map(|&text| Cow::Borrowed(text)).collect()
    } else {
        parallel::map_texts(texts, parallel::STRIP_MIN_BYTES, strip_symbols)
    }
}

/// Apply [`strip_symbols`] to a single text unless symbols are kept.
pub fn prepare_text<'a>(text: &'a str, keep_symbols: bool) -> Cow<'a, str> {
    if keep_symbols {
        return Cow::Borrowed(text);
    }
    if !parallel::worth_parallel(text.len(), parallel::STRIP_MIN_BYTES) {
        return strip_symbols(text);
    }

    // Every character is handled on its own, so the text can be cut anywhere.
    let pieces = parallel::char_pieces(text, parallel::STRIP_MIN_BYTES / 4);
    let stripped: Vec<Cow<'a, str>> = pieces
        .par_iter()
        .map(|&piece| strip_symbols(piece))
        .collect();
    if stripped
        .iter()
        .all(|piece| matches!(piece, Cow::Borrowed(_)))
    {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(stripped.concat())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_letters_marks_and_numbers() {
        for text in [
            "中文",
            "abc123",
            "cafe\u{301}",
            "β2",
            "Ⅻ½",
            "〇々",
            "𠝹",
            "กิ",
        ] {
            assert!(
                matches!(strip_symbols(text), Cow::Borrowed(_)),
                "{text:?} should be unchanged"
            );
        }
    }

    #[test]
    fn replaces_each_symbol_with_one_space() {
        assert_eq!(strip_symbols("你好，世界！"), "你好 世界 ");
        assert_eq!(strip_symbols("AK-47 4.55"), "AK 47 4 55");
        assert_eq!(strip_symbols("中文😀测试\t\n"), "中文 测试  ");
        assert_eq!(strip_symbols("a\u{200B}b\u{AD}c"), "a b c");
        assert_eq!(strip_symbols("ⓐ①"), " ①");
    }

    #[test]
    fn prepare_texts_respects_keep_symbols() {
        let texts = ["a-b", "c"];

        let kept = prepare_texts(&texts, true);
        assert_eq!(kept, vec!["a-b", "c"]);

        let stripped = prepare_texts(&texts, false);
        assert_eq!(stripped, vec!["a b", "c"]);
    }
}
