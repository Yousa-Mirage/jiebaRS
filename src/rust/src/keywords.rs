//! TF-IDF and TextRank keyword extraction for single strings and, in parallel, for batches,
//! including Python jieba-style normalization of TextRank weights.

use extendr_api::{Error, Result};
use jieba_rs::{Keyword, KeywordExtract, TextRank, TfIdf};
use rayon::prelude::*;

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
        texts.par_iter().map(|&text| extract(text)).collect()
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
