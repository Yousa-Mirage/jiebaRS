//! Part-of-speech tagging for `tag` workers, for single strings and, in parallel, for batches.

use extendr_api::{Error, Result};
use jieba_rs::Tag;

use crate::parallel;
use crate::worker::{JiebaWorker, WorkerFamily, is_whitespace_token};

fn tag_with_engine<'a>(worker: &'a JiebaWorker, text: &'a str) -> Vec<Tag<'a>> {
    let use_hmm = worker.use_hmm;
    let mut tags: Vec<Tag<'_>> = worker.engine.tag(text, use_hmm);
    if worker.stop_words.is_empty() {
        tags.retain(|record| !is_whitespace_token(record.word));
    } else {
        tags.retain(|record| worker.keep_token(record.word));
    }
    tags
}

impl JiebaWorker {
    fn ensure_tag_worker(&self) -> Result<()> {
        if let WorkerFamily::Tag = self.family {
            Ok(())
        } else {
            Err(Error::Other(
                "`tagging()` requires a tag worker created with `worker(type = 'tag')`."
                    .to_string(),
            ))
        }
    }

    /// Tag one text. A long text is split at safe points and its pieces are
    /// tagged in parallel; see [`parallel::map_split`].
    pub fn tag_text<'a>(&'a self, text: &'a str) -> Result<Vec<Tag<'a>>> {
        Ok(self.tag_texts(&[text])?.pop().unwrap_or_default())
    }

    /// Tag several texts, in parallel when the input is large enough.
    pub fn tag_texts<'a>(&'a self, texts: &[&'a str]) -> Result<Vec<Vec<Tag<'a>>>> {
        self.ensure_tag_worker()?;

        Ok(parallel::map_split(
            texts,
            parallel::TAG_MIN_BYTES,
            |text| tag_with_engine(self, text),
        ))
    }
}
