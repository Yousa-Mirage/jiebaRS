//! TF-IDF and TextRank keyword extraction for single strings and, in parallel, for batches,
//! including Python jieba-style normalization of TextRank weights.

use extendr_api::prelude::*;
use extendr_api::{Error, Result};
use jieba_rs::{Keyword, KeywordExtract, TextRank, TfIdf};

use crate::parallel;
use crate::worker::JiebaWorker;

impl JiebaWorker {
    fn tfidf(&self) -> Result<&TfIdf> {
        self.keyword_extractor.as_ref().ok_or_else(|| {
            Error::Other("This worker is not configured for TF-IDF keyword extraction.".to_string())
        })
    }

    fn textrank(&self) -> Result<&TextRank> {
        self.textrank_extractor.as_ref().ok_or_else(|| {
            Error::Other(
                "This worker is not configured for TextRank keyword extraction.".to_string(),
            )
        })
    }

    fn tfidf_one(&self, extractor: &TfIdf, text: &str) -> Vec<Keyword> {
        extractor.extract_keywords(&self.engine, text, self.top_n, vec![])
    }

    /// TextRank keywords with Python jieba's weight normalization.
    ///
    /// The normalization needs the minimum rank over all candidate words, so
    /// every candidate is ranked first and the list is truncated to `top_n`
    /// afterwards. `jieba-rs` orders candidates by rank and then by first
    /// occurrence, so the selected keywords and their order are the same as
    /// asking `jieba-rs` for `top_n` directly.
    fn textrank_one(&self, extractor: &TextRank, text: &str) -> Vec<Keyword> {
        if self.top_n == 0 {
            return Vec::new();
        }

        let mut keywords = extractor.extract_keywords(&self.engine, text, usize::MAX, vec![]);
        normalize_textrank_weights(&mut keywords);
        keywords.truncate(self.top_n);
        keywords
    }

    fn par_extract<F>(texts: &[&str], extract: F) -> Vec<Vec<Keyword>>
    where
        F: Fn(&str) -> Vec<Keyword> + Sync,
    {
        // Keyword weights depend on the whole text, so texts are never split.
        parallel::map_texts(texts, parallel::KEYWORDS_MIN_BYTES, extract)
    }

    pub fn extract_keywords(&self, text: &str) -> Result<Vec<Keyword>> {
        Ok(self.tfidf_one(self.tfidf()?, text))
    }

    pub fn extract_keywords_batch(&self, texts: &[&str]) -> Result<Vec<Vec<Keyword>>> {
        let extractor = self.tfidf()?;
        Ok(Self::par_extract(texts, |text| {
            self.tfidf_one(extractor, text)
        }))
    }

    pub fn extract_textrank(&self, text: &str) -> Result<Vec<Keyword>> {
        Ok(self.textrank_one(self.textrank()?, text))
    }

    pub fn extract_textrank_batch(&self, texts: &[&str]) -> Result<Vec<Vec<Keyword>>> {
        let extractor = self.textrank()?;
        Ok(Self::par_extract(texts, |text| {
            self.textrank_one(extractor, text)
        }))
    }
}

/// The shapes `keywords()` and `textrank()` can return, matching their
/// `format` argument (validated in R).
#[derive(Clone, Copy)]
pub enum KeywordFormat {
    /// A numeric vector of weights, named by keyword.
    Vector,
    /// A data frame with `term` and `weight` columns.
    DataFrame,
    /// A character vector of keywords, named by weight (the `jiebaR` layout).
    Legacy,
}

impl KeywordFormat {
    pub fn from_r(format: &str) -> Result<Self> {
        match format {
            "vector" => Ok(Self::Vector),
            "data.frame" => Ok(Self::DataFrame),
            "legacy" => Ok(Self::Legacy),
            _ => Err(Error::Other(format!("Unknown keyword format `{format}`."))),
        }
    }
}

/// One document's keywords as an R object in `format`.
pub fn keywords_to_r(records: &[Keyword], format: KeywordFormat) -> Result<Robj> {
    shape(None, records.iter(), format)
}

/// Several documents' keywords: a list with one result per document or, when
/// `flatten` is `TRUE`, one combined result. A combined data frame starts with
/// a `doc_id` column giving each row's document (1-based).
pub fn keyword_batch_to_r(
    results: &[Vec<Keyword>],
    format: KeywordFormat,
    flatten: bool,
) -> Result<Robj> {
    if !flatten {
        let docs = results
            .iter()
            .map(|records| keywords_to_r(records, format))
            .collect::<Result<Vec<_>>>()?;
        return Ok(List::from_values(docs).into());
    }

    let doc_ids: Vec<i32> = results
        .iter()
        .enumerate()
        .flat_map(|(i, records)| {
            // Documents come from an R character vector, so they fit in i32.
            let id = i32::try_from(i + 1).unwrap_or(i32::MAX);
            std::iter::repeat_n(id, records.len())
        })
        .collect();
    shape(Some(doc_ids), results.iter().flatten(), format)
}

fn shape<'a, I>(doc_ids: Option<Vec<i32>>, records: I, format: KeywordFormat) -> Result<Robj>
where
    I: Iterator<Item = &'a Keyword> + Clone,
{
    let keywords = || records.clone().map(|record| record.keyword.as_str());
    let weights = || records.clone().map(|record| record.weight);

    let out: Robj = match format {
        KeywordFormat::Vector => {
            let mut v: Robj = Doubles::from_values(weights().collect::<Vec<_>>()).into();
            v.set_names(keywords().collect::<Vec<_>>())?;
            v
        }
        KeywordFormat::Legacy => {
            let mut v: Robj = Strings::from_values(keywords().collect::<Vec<_>>()).into();
            v.set_names(weights().map(format_g17).collect::<Vec<_>>())?;
            v
        }
        KeywordFormat::DataFrame => {
            let term = Strings::from_values(keywords().collect::<Vec<_>>());
            let weight = Doubles::from_values(weights().collect::<Vec<_>>());
            let n = term.len();
            let mut df: Robj = match doc_ids {
                Some(ids) => list!(
                    doc_id = Integers::from_values(ids),
                    term = term,
                    weight = weight
                ),
                None => list!(term = term, weight = weight),
            }
            .into();
            // Same attributes, in the same order, as `new_df()` in R.
            df.set_class(["data.frame"])?;
            df.set_attrib(row_names_symbol(), compact_row_names(n))?;
            df
        }
    };
    Ok(out)
}

/// R's compact representation of automatic row names, `c(NA, -n)`.
fn compact_row_names(n: usize) -> Integers {
    if n == 0 {
        return Integers::new(0);
    }
    // Rows come from R vectors, so `n` fits in i32.
    let n = i32::try_from(n).unwrap_or(i32::MAX);
    Integers::from_values([Rint::na(), Rint::from(-n)])
}

/// Format `x` like C's `printf("%.17g", x)`, as R's `sprintf("%.17g", x)` does.
///
/// With precision P = 17 and X the decimal exponent of `x` rounded to P
/// significant digits, C uses fixed notation with P - 1 - X decimals when
/// -4 <= X < P and scientific notation otherwise, then removes trailing zeros.
fn format_g17(x: f64) -> String {
    const P: i32 = 17;
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Inf" } else { "-Inf" }.to_string();
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0" } else { "0" }.to_string();
    }

    // Rust's exponent formatting rounds correctly to P significant digits.
    let scientific = format!("{:.*e}", (P - 1) as usize, x);
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);

    if (-4..P).contains(&exponent) {
        let decimals = usize::try_from(P - 1 - exponent).unwrap_or(0);
        trim_fraction(&format!("{x:.decimals$}")).to_string()
    } else {
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim_fraction(mantissa), exponent.abs())
    }
}

/// Remove trailing zeros after a decimal point, and the point if nothing is left.
fn trim_fraction(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

/// Rescale TextRank weights in place exactly as Python jieba's
/// `UndirectWeightedGraph.rank()` does:
///
/// `weight = (w - min / 10) / (max - min / 10)`
///
/// where `min` and `max` are taken over all candidate words, so the top
/// keyword gets weight 1. The transformation is invariant to the constant
/// factor `jieba-rs` multiplies raw ranks by, and it preserves their order.
fn normalize_textrank_weights(keywords: &mut [Keyword]) {
    let (min, max) = keywords
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), k| {
            (lo.min(k.weight), hi.max(k.weight))
        });
    let offset = min / 10.0;
    let scale = max - offset;

    for keyword in keywords {
        keyword.weight = (keyword.weight - offset) / scale;
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_textrank_weights;
    use jieba_rs::Keyword;

    fn keywords(weights: &[f64]) -> Vec<Keyword> {
        weights
            .iter()
            .enumerate()
            .map(|(i, &weight)| Keyword {
                keyword: i.to_string(),
                weight,
                tag: String::new(),
            })
            .collect()
    }

    fn weights(keywords: &[Keyword]) -> Vec<f64> {
        keywords.iter().map(|k| k.weight).collect()
    }

    #[test]
    fn matches_python_jieba_formula() {
        let mut ks = keywords(&[4.0e10, 2.0e10, 1.0e10]);
        normalize_textrank_weights(&mut ks);
        // min / 10 = 0.1e10, max - min / 10 = 3.9e10.
        let expected = [1.0, 1.9 / 3.9, 0.9 / 3.9];
        for (got, want) in weights(&ks).iter().zip(expected) {
            assert!((got - want).abs() < 1e-12, "{got} != {want}");
        }
    }

    #[test]
    fn is_scale_invariant() {
        let mut raw = keywords(&[1.7, 1.2, 0.4]);
        let mut scaled = keywords(&[1.7e10, 1.2e10, 0.4e10]);
        normalize_textrank_weights(&mut raw);
        normalize_textrank_weights(&mut scaled);
        for (a, b) in weights(&raw).iter().zip(weights(&scaled)) {
            assert!((a - b).abs() < 1e-12, "{a} != {b}");
        }
    }

    #[test]
    fn handles_single_and_empty_input() {
        let mut one = keywords(&[3.0e10]);
        normalize_textrank_weights(&mut one);
        assert_eq!(weights(&one), vec![1.0]);

        let mut none = keywords(&[]);
        normalize_textrank_weights(&mut none);
        assert!(none.is_empty());
    }
}
