//! Adding user words, with optional tags and frequencies, to an existing worker for
//! `new_user_word()`.

use extendr_api::prelude::*;
use extendr_api::wrapper::Nullable;

use crate::worker::JiebaWorker;

impl JiebaWorker {
    /// Add `words` to the worker's dictionary.
    pub fn add_user_words(&mut self, words: &Strings, tags: &Strings, freq: &Nullable<Integers>) {
        if words.is_empty() {
            return;
        }

        let tag_values: Vec<Option<&str>> = tags
            .iter()
            .map(|tag| {
                if tag.is_na() {
                    None
                } else {
                    Some(tag.as_ref())
                }
            })
            .collect();

        let freq_values: Vec<Option<usize>> = match freq {
            Nullable::Null => vec![None],
            Nullable::NotNull(freqs) => {
                let freqs: &[Rint] = freqs;
                freqs
                    .iter()
                    .map(|&freq| Option::<i32>::from(freq).and_then(|v| usize::try_from(v).ok()))
                    .collect()
            }
        };

        let engine = self.engine_mut();
        for (i, word) in words.iter().enumerate() {
            let tag = tag_values[i % tag_values.len()];
            let freq = freq_values[i % freq_values.len()];
            engine.add_word(word, freq, tag);
        }
    }
}
