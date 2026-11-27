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

    fn extract_with<E: KeywordExtract>(&self, extractor: &E, text: &str) -> Vec<Keyword> {
        extractor.extract_keywords(&self.engine, text, self.top_n, vec![])
    }

    fn extract_batch_with<E: KeywordExtract + Sync>(
        &self,
        extractor: &E,
        texts: &[&str],
    ) -> Vec<Vec<Keyword>> {
        texts
            .par_iter()
            .map(|&text| self.extract_with(extractor, text))
            .collect()
    }

    pub fn extract_keywords(&self, text: &str) -> Result<Vec<Keyword>> {
        Ok(self.extract_with(self.tfidf()?, text))
    }

    pub fn extract_keywords_batch(&self, texts: &[&str]) -> Result<Vec<Vec<Keyword>>> {
        Ok(self.extract_batch_with(self.tfidf()?, texts))
    }

    pub fn extract_textrank(&self, text: &str) -> Result<Vec<Keyword>> {
        Ok(self.extract_with(self.textrank()?, text))
    }

    pub fn extract_textrank_batch(&self, texts: &[&str]) -> Result<Vec<Vec<Keyword>>> {
        Ok(self.extract_batch_with(self.textrank()?, texts))
    }
}
