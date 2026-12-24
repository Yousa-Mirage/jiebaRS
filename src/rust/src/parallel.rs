//! When to process text in parallel, and how to split long texts safely.
//!
//! Waking rayon's thread pool costs tens of microseconds, and converting
//! results to R runs on one thread either way, so parallel work only pays off
//! above a size that depends on how much work each byte needs. Each task has
//! one threshold: from that total input size it runs in parallel, and a single
//! text at least that long is split at points where `jieba-rs` starts a new
//! token anyway, so its pieces give exactly the same result.
//!
//! Each threshold is the measured break-even point, so every input size takes
//! the faster path. They depend on how fast `jieba-rs` is, so measure them again
//! when updating it. Speedups of parallel over sequential work with `jieba-rs`
//! 0.12.1, end to end in R on Dream of the Red Chamber with 10 threads:
//!
//! | Task           | Batch of lines, by total size     | One text, by size               |
//! | -------------- | --------------------------------- | ------------------------------- |
//! | Segmentation   | 0.97x 48 KB, 1.05x 56, 1.13x 64   | 0.96x 48 KB, 1.04x 56, 1.14x 64 |
//! | Tagging        | 0.96x 36 KB, 1.04x 42, 1.10x 48   | 0.94x 36 KB, 0.99x 42, 1.07x 48 |
//! | Keywords       | 0.89x 20 KB, 1.04x 26             | (never split)                   |
//! | Symbol removal | 0.82x 16 KB, 1.13x 32 (in Rust)   | (any character boundary)        |
//!
//! Far above the thresholds, a single long text is segmented or tagged about
//! 2.5x faster, and batches several times faster.

use rayon::prelude::*;

/// Segmentation runs in parallel from this total input size.
pub const SEGMENT_MIN_BYTES: usize = 52 * 1024;

/// Tagging does more work per byte than segmentation, so it pays off earlier.
pub const TAG_MIN_BYTES: usize = 42 * 1024;

/// Keyword extraction runs in parallel from this total input size. Keyword
/// weights depend on the whole text, so texts are never split.
pub const KEYWORDS_MIN_BYTES: usize = 24 * 1024;

/// Removing symbols runs in parallel from this total input size.
pub const STRIP_MIN_BYTES: usize = 32 * 1024;

/// Pieces aim for about a quarter of a text per thread, within these bounds.
const PIECE_MIN_BYTES: usize = 2 * 1024;
const PIECE_MAX_BYTES: usize = 64 * 1024;

/// Whether `bytes` of input are worth the cost of starting parallel work.
pub fn worth_parallel(bytes: usize, min_bytes: usize) -> bool {
    bytes >= min_bytes && rayon::current_num_threads() > 1
}

/// Apply `f` to each text, in parallel only if the texts add up to at least
/// `min_bytes`.
pub fn map_texts<'a, T, F>(texts: &[&'a str], min_bytes: usize, f: F) -> Vec<T>
where
    T: Send,
    F: Fn(&'a str) -> T + Sync,
{
    let bytes = texts.iter().map(|text| text.len()).sum();
    if worth_parallel(bytes, min_bytes) {
        texts.par_iter().map(|&text| f(text)).collect()
    } else {
        texts.iter().map(|&text| f(text)).collect()
    }
}

/// Apply `f` to each text and return one result vector per text.
///
/// From `min_bytes` of input in total, the texts are processed in parallel,
/// and every text at least `min_bytes` long is split at safe points (see
/// [`is_split_point`]) into pieces that are processed in parallel too; the
/// results of a text's pieces are concatenated in order. `f` must therefore
/// give the same result on a whole text as on its pieces put together, which
/// holds for segmentation and tagging.
pub fn map_split<'a, T, F>(texts: &[&'a str], min_bytes: usize, f: F) -> Vec<Vec<T>>
where
    T: Send,
    F: Fn(&'a str) -> Vec<T> + Sync,
{
    let bytes = texts.iter().map(|text| text.len()).sum();
    if !worth_parallel(bytes, min_bytes) {
        return texts.iter().map(|&text| f(text)).collect();
    }

    let pieces: Vec<(usize, &'a str)> = texts
        .iter()
        .enumerate()
        .flat_map(|(doc, &text)| {
            split_text(text, min_bytes)
                .into_iter()
                .map(move |piece| (doc, piece))
        })
        .collect();
    if pieces.len() == texts.len() {
        return texts.par_iter().map(|&text| f(text)).collect();
    }

    let results: Vec<Vec<T>> = pieces.par_iter().map(|&(_, piece)| f(piece)).collect();
    let mut out: Vec<Vec<T>> = (0..texts.len()).map(|_| Vec::new()).collect();
    for (&(doc, _), result) in pieces.iter().zip(results) {
        if out[doc].is_empty() {
            out[doc] = result;
        } else {
            out[doc].extend(result);
        }
    }
    out
}

/// Split `text` into pieces of roughly equal size at safe points, or return it
/// whole if it is shorter than `min_bytes`.
pub fn split_text(text: &str, min_bytes: usize) -> Vec<&str> {
    if text.len() < min_bytes {
        return vec![text];
    }
    let target =
        (text.len() / (rayon::current_num_threads() * 4)).clamp(PIECE_MIN_BYTES, PIECE_MAX_BYTES);
    split_at_safe_points(text, target)
}

/// Split `text` into pieces of at least `min_bytes`, each ending right after a
/// split point. A piece may be longer if no split point follows soon; the last
/// piece holds the rest.
fn split_at_safe_points(text: &str, min_bytes: usize) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    while text.len() - start > min_bytes {
        let mut from = start + min_bytes;
        while !text.is_char_boundary(from) {
            from += 1;
        }
        let Some((offset, c)) = text[from..]
            .char_indices()
            .find(|&(_, c)| is_split_point(c))
        else {
            break;
        };
        let end = from + offset + c.len_utf8();
        pieces.push(&text[start..end]);
        start = end;
    }
    if start < text.len() || pieces.is_empty() {
        pieces.push(&text[start..]);
    }
    pieces
}

/// Split `text` at character boundaries into pieces of about `size` bytes, for
/// work that treats every character on its own, such as removing symbols.
pub fn char_pieces(text: &str, size: usize) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let mut end = (start + size).min(text.len());
        while !text.is_char_boundary(end) {
            end += 1;
        }
        pieces.push(&text[start..end]);
        start = end;
    }
    pieces
}

/// Whether `jieba-rs` always ends a token right after `c`, in every mode, so
/// that text can be split after it without changing any result.
///
/// Default and search segmentation and tagging only join characters that are
/// CJK, ASCII letters and digits, or one of `+#&._%-` into words; every other
/// character is a token of its own, except that `"\r\n"` stays together. Full
/// segmentation joins runs of ASCII letters, digits, `+`, `#`, and `\n`. So a
/// split point is any character outside all of these sets: ASCII whitespace
/// and punctuation, and common non-ASCII spaces and Chinese punctuation, none
/// of which lie in the CJK ranges `jieba-rs` uses.
pub fn is_split_point(c: char) -> bool {
    if c.is_ascii() {
        !(c.is_ascii_alphanumeric()
            || matches!(c, '+' | '#' | '&' | '.' | '_' | '%' | '-' | '\n' | '\r'))
    } else {
        matches!(
            c,
            '\u{3000}'
                | '、'
                | '。'
                | '，'
                | '；'
                | '：'
                | '？'
                | '！'
                | '“'
                | '”'
                | '‘'
                | '’'
                | '（'
                | '）'
                | '《'
                | '》'
                | '…'
                | '—'
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_only_after_split_points_and_keeps_all_text() {
        let text = "第一句话。第二句话，有English words和C++代码。\r\n第三段：完！";
        let pieces = split_at_safe_points(text, 1);
        assert_eq!(pieces.concat(), text);
        assert!(pieces.len() > 3);
        for piece in &pieces[..pieces.len() - 1] {
            let last = piece.chars().next_back();
            assert!(last.is_some_and(is_split_point), "{piece:?}");
        }
    }

    #[test]
    fn short_texts_are_not_split() {
        assert_eq!(
            split_text("南京市长江大桥", SEGMENT_MIN_BYTES),
            vec!["南京市长江大桥"]
        );
        assert_eq!(
            split_at_safe_points("没有分割点的长文本", 1),
            vec!["没有分割点的长文本"]
        );
    }

    #[test]
    fn char_pieces_cover_the_text_at_char_boundaries() {
        let text = "中文和English混合😀的文本";
        for size in 1..8 {
            assert_eq!(char_pieces(text, size).concat(), text);
        }
    }

    /// Every way `jieba-rs` segments or tags text, as plain word lists.
    fn all_modes(jieba: &jieba_rs::Jieba, text: &str) -> Vec<Vec<String>> {
        let words = |tokens: Vec<jieba_rs::Token<'_>>| {
            tokens
                .into_iter()
                .map(|t| t.word.to_string())
                .collect::<Vec<_>>()
        };
        vec![
            words(jieba.cut(text, true)),
            words(jieba.cut(text, false)),
            words(jieba.cut_all(text)),
            words(jieba.cut_for_search(text, true)),
            words(jieba.cut_for_search(text, false)),
            jieba
                .tag(text, true)
                .into_iter()
                .map(|t| format!("{}/{}", t.word, t.tag))
                .collect(),
        ]
    }

    /// Splitting at every split point must not change any mode's result.
    fn assert_split_is_invisible(jieba: &jieba_rs::Jieba, text: &str) {
        let pieces = split_at_safe_points(text, 1);
        assert!(pieces.len() > 10, "only {} pieces", pieces.len());
        let whole = all_modes(jieba, text);
        let mut joined = vec![Vec::new(); whole.len()];
        for piece in &pieces {
            for (mode, words) in all_modes(jieba, piece).into_iter().enumerate() {
                joined[mode].extend(words);
            }
        }
        for (mode, (whole, joined)) in whole.iter().zip(&joined).enumerate() {
            assert_eq!(whole, joined, "mode {mode} differs after splitting");
        }
    }

    #[test]
    fn splitting_preserves_every_mode_on_tricky_text() {
        let jieba = jieba_rs::Jieba::new();
        let text = "我来到北京清华大学，C++和C#都是语言。版本v2.5.1-rc_1占50%&更多！\r\n\
                    “你好”，他说：“New York很大。”\t鸿渐笑嘻嘻地说……\n\
                    abc\ndef 123，ＡＢＣ　全角空格；（括号）《书名》——破折号。末尾";
        assert_split_is_invisible(&jieba, text);
    }

    #[test]
    fn splitting_preserves_every_mode_on_a_novel() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/hongloumeng/hongloumeng.txt"
        );
        let Ok(novel) = std::fs::read_to_string(path) else {
            return; // The example corpus is not part of the package sources.
        };
        let jieba = jieba_rs::Jieba::new();
        // The first 60,000 characters, split at every split point.
        let end = novel
            .char_indices()
            .nth(60_000)
            .map_or(novel.len(), |(i, _)| i);
        assert_split_is_invisible(&jieba, &novel[..end]);
    }

    #[test]
    fn map_split_concatenates_pieces_in_order() {
        let long: String = "这是一个句子。".repeat(5000);
        let texts = ["短文本", long.as_str(), ""];
        let words = |text: &str| text.chars().map(String::from).collect::<Vec<_>>();
        let expected: Vec<Vec<String>> = texts.iter().map(|text| words(text)).collect();
        assert_eq!(map_split(&texts, 1024, words), expected);
    }
}
