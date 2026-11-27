//! Segmentation for `mix`, `mp`, `hmm`, `full`, and `query` workers, for single strings and, in
//! parallel, for batches.

use extendr_api::{Error, Result};
use rayon::prelude::*;

use crate::worker::{JiebaWorker, SegmentMode, WorkerFamily, is_whitespace_token};

fn segment_with_mode<'a>(worker: &JiebaWorker, mode: SegmentMode, text: &'a str) -> Vec<&'a str> {
    let engine = &worker.engine;
    let use_hmm = worker.use_hmm;

    let mut tokens = match mode {
        SegmentMode::Mix => engine.cut(text, use_hmm),
        SegmentMode::Mp => engine.cut(text, false),
        SegmentMode::Hmm => engine.cut(text, true),
        SegmentMode::Full => engine.cut_all(text),
        SegmentMode::Query => engine.cut_for_search(text, use_hmm),
    };
    if worker.stop_words.is_empty() {
        tokens.retain(|token| !is_whitespace_token(token.word));
    } else {
        tokens.retain(|token| worker.keep_token(token.word));
    }
    tokens.into_iter().map(|token| token.word).collect()
}

impl JiebaWorker {
    fn get_segment_mode(&self) -> Result<SegmentMode> {
        match self.family {
            WorkerFamily::Segment(mode) => Ok(mode),
            WorkerFamily::Tag => Err(Error::Other(
                "`segment()` requires a segmentation worker, not a tag worker.".to_string(),
            )),
            WorkerFamily::Keywords => Err(Error::Other(
                "`segment()` requires a segmentation worker, not a keyword worker.".to_string(),
            )),
            WorkerFamily::TextRank => Err(Error::Other(
                "`segment()` requires a segmentation worker, not a TextRank worker.".to_string(),
            )),
        }
    }

    pub fn segment_text<'a>(&'a self, text: &'a str) -> Result<Vec<&'a str>> {
        let mode = self.get_segment_mode()?;
        let tokens = segment_with_mode(self, mode, text);
        Ok(tokens)
    }

    pub fn segment_texts<'a>(&'a self, texts: &'a [&'a str]) -> Result<Vec<Vec<&'a str>>> {
        let mode = self.get_segment_mode()?;
        let tokens = texts
            .par_iter()
            .map(|&text| segment_with_mode(self, mode, text))
            .collect::<Vec<_>>();
        Ok(tokens)
    }
}
