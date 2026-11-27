//! The native `JiebaWorker`: worker types, construction from the R configuration (dictionaries, HMM
//! model, IDF file, stop words), and the token filters shared by segmentation, tagging, and keyword
//! extraction.

use std::collections::BTreeSet;
use std::io::Cursor;

use ahash::AHashSet;

use extendr_api::prelude::*;
use extendr_api::{Error, Result};
use jieba_rs::{HmmModel, Jieba, KeywordExtractConfig, TextRank, TfIdf};

use crate::file_reader::{DictionaryKind, read_dictionary, read_idf_dictionary, read_utf8_file};

/// Construction parameters for [`JiebaWorker`].
pub struct WorkerConfig<'a> {
    pub worker_type: &'a str,
    pub use_hmm: bool,
    pub hmm_model: &'a str,
    pub idf_path: &'a str,
    pub dict_path: &'a str,
    pub user_paths: Vec<String>,
    pub top_n: u32,
    pub min_keyword_length: u32,
    pub stop_words: Vec<String>,
    pub keep_symbols: bool,
}

#[derive(Clone, Copy)]
pub enum WorkerFamily {
    Segment(SegmentMode),
    Tag,
    Keywords,
    TextRank,
}

#[derive(Clone, Copy)]
pub enum SegmentMode {
    Mix,
    Mp,
    Hmm,
    Full,
    Query,
}

impl WorkerFamily {
    fn from_type(worker_type: &str) -> Result<Self> {
        match worker_type {
            "mix" => Ok(Self::Segment(SegmentMode::Mix)),
            "mp" => Ok(Self::Segment(SegmentMode::Mp)),
            "hmm" => Ok(Self::Segment(SegmentMode::Hmm)),
            "full" => Ok(Self::Segment(SegmentMode::Full)),
            "query" => Ok(Self::Segment(SegmentMode::Query)),
            "tag" => Ok(Self::Tag),
            "keywords" => Ok(Self::Keywords),
            "textrank" => Ok(Self::TextRank),
            _ => Err(Error::Other(format!(
                "Unsupported worker type `{worker_type}`. Supported types are `mix`, `mp`, `hmm`, `full`, `query`, `tag`, `keywords`, and `textrank`."
            ))),
        }
    }
}

#[extendr]
pub struct JiebaWorker {
    pub engine: Jieba,
    pub family: WorkerFamily,
    pub use_hmm: bool,
    pub top_n: usize,
    pub min_keyword_length: usize,
    pub stop_words: AHashSet<String>,
    pub keyword_extractor: Option<TfIdf>,
    pub textrank_extractor: Option<TextRank>,
    pub keep_symbols: bool,
}

impl JiebaWorker {
    pub fn new(config: WorkerConfig<'_>) -> Result<Self> {
        let WorkerConfig {
            worker_type,
            use_hmm,
            hmm_model,
            idf_path,
            dict_path,
            user_paths,
            top_n,
            min_keyword_length,
            stop_words,
            keep_symbols,
        } = config;

        let family = WorkerFamily::from_type(worker_type)?;
        let top_n = top_n as usize;
        let min_keyword_length = min_keyword_length as usize;
        let stop_words: AHashSet<String> = stop_words
            .into_iter()
            .map(|word| word.to_lowercase())
            .collect();
        let keyword_stop_words = keyword_stop_words(&stop_words);
        let textrank_stop_words = keyword_stop_words.clone();

        let keyword_extractor = match family {
            WorkerFamily::Keywords => {
                let config = KeywordExtractConfig::builder()
                    .set_stop_words(keyword_stop_words)
                    .use_hmm(use_hmm)
                    .min_keyword_length(min_keyword_length)
                    .build();

                let extractor = if idf_path.is_empty() {
                    let mut e = TfIdf::default();
                    *e.config_mut() = config;
                    e
                } else {
                    let contents = read_idf_dictionary(idf_path)?;
                    let mut reader = Cursor::new(contents);
                    TfIdf::new(Some(&mut reader), config)
                };
                Some(extractor)
            }
            WorkerFamily::Segment(_) | WorkerFamily::Tag | WorkerFamily::TextRank => None,
        };

        let textrank_extractor = match family {
            WorkerFamily::TextRank => {
                let config = KeywordExtractConfig::builder()
                    .set_stop_words(textrank_stop_words)
                    .use_hmm(use_hmm)
                    .min_keyword_length(min_keyword_length)
                    .build();
                Some(TextRank::new(5, config))
            }
            WorkerFamily::Segment(_) | WorkerFamily::Tag | WorkerFamily::Keywords => None,
        };

        let mut engine = if dict_path.is_empty() {
            // Default: use the embedded dictionary.
            Jieba::new()
        } else {
            // `dict` replaces the main dictionary entirely.
            let entries = read_dictionary(dict_path, DictionaryKind::Main)?;
            let normalized = entries
                .into_iter()
                .map(|entry| {
                    let frequency = entry.frequency.unwrap_or(1);
                    match entry.tag {
                        Some(tag) => format!("{} {frequency} {tag}\n", entry.word),
                        None => format!("{} {frequency}\n", entry.word),
                    }
                })
                .collect::<String>();
            let mut reader = Cursor::new(normalized);
            Jieba::with_dict(&mut reader).map_err(|err| {
                Error::Other(format!(
                    "Failed to load custom main dictionary `{dict_path}`: {err}"
                ))
            })?
        };

        // `user` appends to whatever dictionary is in place (default or
        // custom `dict`).
        for user_path in &user_paths {
            for entry in read_dictionary(user_path, DictionaryKind::User)? {
                engine.add_word(&entry.word, entry.frequency, entry.tag.as_deref());
            }
        }

        if !hmm_model.is_empty() {
            let contents = read_utf8_file(hmm_model, "custom HMM model")?;
            let mut reader = Cursor::new(contents);
            let model = HmmModel::load(&mut reader).map_err(|err| {
                Error::Other(format!(
                    "Failed to load custom HMM model `{hmm_model}`: {err}"
                ))
            })?;
            engine.set_hmm_model(model);
        }

        Ok(Self {
            engine,
            family,
            use_hmm,
            top_n,
            min_keyword_length,
            stop_words,
            keyword_extractor,
            textrank_extractor,
            keep_symbols,
        })
    }

    pub fn keep_token(&self, token: &str) -> bool {
        !is_whitespace_token(token) && !is_stop_word(&self.stop_words, token)
    }
}

/// Stop words for the TF-IDF and TextRank extractors: the user's stop words
/// plus every whitespace token `jieba-rs` can emit (each Unicode `White_Space`
/// character, all of which are at most U+3000, and `"\r\n"`).
fn keyword_stop_words(stop_words: &AHashSet<String>) -> BTreeSet<String> {
    let whitespace = ('\0'..='\u{3000}')
        .filter(|c| c.is_whitespace())
        .map(String::from)
        .chain(std::iter::once("\r\n".to_string()));
    stop_words.iter().cloned().chain(whitespace).collect()
}

/// Case-insensitive stop-word lookup against a set of lowercased stop words.
fn is_stop_word(stop_words: &AHashSet<String>, token: &str) -> bool {
    if stop_words.contains(token) {
        return true;
    }

    let has_uppercase = token.chars().any(char::is_uppercase);
    has_uppercase && stop_words.contains(&token.to_lowercase())
}

/// Whether `token` consists only of whitespace, such as `" "`, `"\n"`,
/// `"\r\n"`, `"\t"`, or the ideographic space `"\u{3000}"`.
pub fn is_whitespace_token(token: &str) -> bool {
    token.chars().all(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use ahash::AHashSet;

    use super::{is_stop_word, is_whitespace_token, keyword_stop_words};

    #[test]
    fn keyword_stop_words_include_all_whitespace_tokens() {
        let user: AHashSet<String> = ["的".to_string()].into_iter().collect();
        let words = keyword_stop_words(&user);
        assert!(words.contains("的"));

        for token in [
            " ", "\t", "\n", "\r", "\r\n", "\u{85}", "\u{a0}", "\u{2028}", "\u{3000}",
        ] {
            assert!(words.contains(token), "{token:?} should be a stop word");
        }

        // Every member besides the user's word and "\r\n" is one whitespace char.
        assert_eq!(words.len(), 1 + 25 + 1);
    }

    #[test]
    fn matches_stop_words_case_insensitively() {
        let stop_words: AHashSet<String> = ["hello", "straße", "的"]
            .into_iter()
            .map(String::from)
            .collect();
        for token in ["hello", "Hello", "HELLO", "STRASSE", "Straße", "的"] {
            let expected = token != "STRASSE";
            assert_eq!(is_stop_word(&stop_words, token), expected, "{token:?}");
        }
        assert!(!is_stop_word(&stop_words, "world"));
    }

    #[test]
    fn detects_whitespace_tokens() {
        for token in [" ", "\n", "\r\n", "\t", "\u{3000}", "  "] {
            assert!(is_whitespace_token(token), "{token:?} should be whitespace");
        }
        for token in ["a", "中文", "-", " a"] {
            assert!(!is_whitespace_token(token), "{token:?} should be kept");
        }
    }
}
