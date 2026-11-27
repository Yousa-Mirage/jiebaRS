//! N-gram counting for `count_ngrams()`.
//!
//! Each requested size is counted in one pass over the documents, keyed on
//! borrowed token windows, so a joined string is built only once per unique
//! n-gram. Sizes are counted in parallel.

use ahash::AHashMap;
use extendr_api::Result;
use extendr_api::prelude::*;
use rayon::prelude::*;

/// A token, or `None` for a missing value (`NA`) that breaks n-grams.
pub type Token<'a> = Option<&'a str>;

/// The `term`, `n`, and `count` columns returned to `count_ngrams()`.
pub struct NgramTable {
    pub terms: Vec<String>,
    pub n: Vec<i32>,
    pub counts: Vec<i32>,
}

/// Count the n-grams of `docs`, an R list of UTF-8 character vectors, for
/// each size in `sizes`.
///
/// Rows are ordered by size (as given) and then by first appearance, or, when
/// `sort` is `TRUE`, stably by decreasing count.
pub fn count_ngrams_table(
    docs: &List,
    sizes: &Integers,
    sep: &str,
    sort: bool,
) -> Result<NgramTable> {
    let docs = docs
        .values()
        .map(Strings::try_from)
        .collect::<Result<Vec<_>>>()?;
    let tokens: Vec<Vec<Token<'_>>> = docs.iter().map(doc_tokens).collect();
    let sizes = sizes_from_r(sizes);

    Ok(NgramTable::new(count_ngrams(&tokens, &sizes, sep), sort))
}

/// Borrow the tokens of one document, mapping `NA` to `None`.
fn doc_tokens(doc: &Strings) -> Vec<Token<'_>> {
    // Don't iterate over an empty character vector: R gives it a sentinel data
    // pointer that is not valid for building a slice.
    if doc.is_empty() {
        return Vec::new();
    }
    doc.iter()
        .map(|s| if s.is_na() { None } else { Some(s.as_ref()) })
        .collect()
}

/// Convert the n-gram sizes. They are validated in R by `count_ngrams()` as
/// unique positive integers, so no check is repeated here.
fn sizes_from_r(sizes: &Integers) -> Vec<usize> {
    sizes
        .iter()
        .filter_map(Option::<i32>::from)
        .filter_map(|n| usize::try_from(n).ok())
        .collect()
}

impl NgramTable {
    /// Concatenate the counts of each size into one table.
    fn new(results: Vec<NgramCounts>, sort: bool) -> Self {
        let total = results.iter().map(|r| r.terms.len()).sum();
        let mut table = Self {
            terms: Vec::with_capacity(total),
            n: Vec::with_capacity(total),
            counts: Vec::with_capacity(total),
        };
        for result in results {
            // Sizes come from an R integer vector, so they fit in i32.
            let n = i32::try_from(result.n).unwrap_or(i32::MAX);
            table.n.extend(std::iter::repeat_n(n, result.terms.len()));
            table.terms.extend(result.terms);
            table.counts.extend(result.counts);
        }
        if sort {
            table.sort_by_count();
        }
        table
    }

    /// Stable sort by decreasing count, like
    /// `order(count, decreasing = TRUE, method = "radix")` in R.
    fn sort_by_count(&mut self) {
        let mut order: Vec<usize> = (0..self.counts.len()).collect();
        order.sort_by(|&a, &b| self.counts[b].cmp(&self.counts[a]));

        let terms = order
            .iter()
            .map(|&i| std::mem::take(&mut self.terms[i]))
            .collect();
        self.terms = terms;
        self.n = order.iter().map(|&i| self.n[i]).collect();
        self.counts = order.iter().map(|&i| self.counts[i]).collect();
    }
}

/// The unique n-grams of one size with their counts, in order of first
/// appearance across the documents.
pub struct NgramCounts {
    pub n: usize,
    pub terms: Vec<String>,
    pub counts: Vec<i32>,
}

/// Count the n-grams of each size in `sizes`, in the order given.
///
/// An n-gram is a run of `n` consecutive tokens within one document; any
/// window containing a missing token is skipped. Terms join their tokens with
/// `sep`, except that a 1-gram is the token itself.
pub fn count_ngrams(docs: &[Vec<Token<'_>>], sizes: &[usize], sep: &str) -> Vec<NgramCounts> {
    // Sizes are counted in parallel only when there is enough work to
    // outweigh starting the thread pool.
    let tokens: usize = docs.iter().map(Vec::len).sum();
    if sizes.len() > 1 && tokens >= NGRAM_PARALLEL_MIN_TOKENS && rayon::current_num_threads() > 1 {
        sizes
            .par_iter()
            .map(|&n| count_one_size(docs, n, sep))
            .collect()
    } else {
        sizes
            .iter()
            .map(|&n| count_one_size(docs, n, sep))
            .collect()
    }
}

/// About the number of tokens in 16 KiB of Chinese text. Counting a token is
/// cheap, so this is a conservative bound for when parallel counting pays off.
const NGRAM_PARALLEL_MIN_TOKENS: usize = 4 * 1024;

fn count_one_size(docs: &[Vec<Token<'_>>], n: usize, sep: &str) -> NgramCounts {
    let mut index: AHashMap<&[Token<'_>], usize> = AHashMap::new();
    let mut first_seen: Vec<&[Token<'_>]> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();

    for doc in docs {
        if n == 0 || doc.len() < n {
            continue;
        }
        for window in doc.windows(n) {
            if window.iter().any(Option::is_none) {
                continue;
            }
            match index.get(window) {
                Some(&i) => counts[i] += 1,
                None => {
                    index.insert(window, first_seen.len());
                    first_seen.push(window);
                    counts.push(1);
                }
            }
        }
    }

    let terms = first_seen.iter().map(|window| join(window, sep)).collect();
    NgramCounts { n, terms, counts }
}

fn join(window: &[Token<'_>], sep: &str) -> String {
    let mut words = window.iter().flatten();
    let mut term = String::new();
    if let Some(first) = words.next() {
        term.push_str(first);
    }
    for word in words {
        term.push_str(sep);
        term.push_str(word);
    }
    term
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc<'a>(tokens: &[&'a str]) -> Vec<Token<'a>> {
        tokens
            .iter()
            .map(|&t| if t == "NA" { None } else { Some(t) })
            .collect()
    }

    fn pairs(result: &NgramCounts) -> Vec<(&str, i32)> {
        result
            .terms
            .iter()
            .map(String::as_str)
            .zip(result.counts.iter().copied())
            .collect()
    }

    #[test]
    fn counts_in_first_appearance_order() {
        let docs = vec![doc(&["b", "a", "b", "a"]), doc(&["a", "b"])];
        let result = count_ngrams(&docs, &[1, 2], " ");
        assert_eq!(pairs(&result[0]), vec![("b", 3), ("a", 3)]);
        assert_eq!(pairs(&result[1]), vec![("b a", 2), ("a b", 2)]);
    }

    #[test]
    fn missing_tokens_break_ngrams_and_docs_do_not_join() {
        let docs = vec![doc(&["a", "b", "NA", "b", "c"]), doc(&["c", "a"])];
        let result = count_ngrams(&docs, &[2, 3, 1], "+");
        assert_eq!(pairs(&result[0]), vec![("a+b", 1), ("b+c", 1), ("c+a", 1)]);
        assert!(result[1].terms.is_empty());
        assert_eq!(pairs(&result[2]), vec![("a", 2), ("b", 2), ("c", 2)]);
    }

    #[test]
    fn table_sorts_stably_by_decreasing_count() {
        let docs = vec![doc(&["x", "y", "z", "x", "y"])];
        let table = NgramTable::new(count_ngrams(&docs, &[1, 2], " "), true);
        let rows: Vec<(&str, i32, i32)> = table
            .terms
            .iter()
            .map(String::as_str)
            .zip(table.n.iter().copied())
            .zip(table.counts.iter().copied())
            .map(|((t, n), c)| (t, n, c))
            .collect();
        assert_eq!(
            rows,
            vec![
                ("x", 1, 2),
                ("y", 1, 2),
                ("x y", 2, 2),
                ("z", 1, 1),
                ("y z", 2, 1),
                ("z x", 2, 1),
            ]
        );

        let unsorted = NgramTable::new(count_ngrams(&docs, &[1, 2], " "), false);
        assert_eq!(unsorted.terms, vec!["x", "y", "z", "x y", "y z", "z x"]);
        assert_eq!(unsorted.n, vec![1, 1, 1, 2, 2, 2]);
    }

    #[test]
    fn handles_sizes_larger_than_documents_and_empty_input() {
        let docs = vec![doc(&["a", "b"]), Vec::new()];
        assert!(count_ngrams(&docs, &[3], " ")[0].terms.is_empty());
        assert!(
            count_ngrams(&[], &[1, 2], " ")
                .iter()
                .all(|r| r.terms.is_empty())
        );
    }
}
