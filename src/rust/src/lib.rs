mod cidian;
mod file_reader;
mod keywords;
mod ngrams;
mod parallel;
mod segment;
mod symbol;
mod tag;
mod user_dict;
mod worker;

use extendr_api::Result;
use extendr_api::prelude::*;
use keywords::KeywordFormat;
use symbol::{prepare_text, prepare_texts};
use worker::{JiebaWorker, WorkerConfig};

/// Create an internal native jieba worker.
///
/// Internal bridge used by [worker()] to allocate a native `JiebaWorker`.
///
/// @param worker_type Character scalar naming the worker type. Currently
///   supports `"mix"`, `"mp"`, `"hmm"`, `"full"`, `"query"`, `"tag"`,
///   `"keywords"`, and `"textrank"`.
/// @param use_hmm Logical scalar indicating whether HMM fallback should be
///   enabled for segmentation.
/// @param hmm_model Character scalar containing a custom HMM model path, or an
///   empty string to use the embedded model.
/// @param idf_path Character scalar containing a custom IDF dictionary path, or
///   an empty string to use the embedded dictionary.
/// @param dict_path Character scalar containing a custom main dictionary path,
///   or an empty string to use the embedded dictionary. When provided, the
///   custom file *replaces* the embedded main dictionary entirely.
/// @param user_paths Character vector containing user dictionary paths. User
///   entries are *appended* to the main dictionary in the supplied order.
/// @param top_n Integer scalar giving the number of keywords retained by
///   keyword workers.
/// @param min_keyword_length Positive integer scalar giving the minimum number
///   of Unicode scalar values in terms retained by keyword workers.
/// @param stop_words Character vector of normalized UTF-8 stop words passed to
///   the native worker.
/// @param keep_symbols Logical scalar. When `FALSE`, characters outside the
///   Unicode Letter, Mark, and Number categories are replaced with spaces
///   before text is processed.
///
/// @return A native `JiebaWorker` handle.
/// @noRd
/// @keywords internal
#[extendr]
#[allow(clippy::too_many_arguments)]
fn new_worker(
    worker_type: &str,
    use_hmm: bool,
    hmm_model: &str,
    idf_path: &str,
    dict_path: &str,
    user_paths: Vec<String>,
    top_n: u32,
    min_keyword_length: u32,
    stop_words: Vec<String>,
    keep_symbols: bool,
) -> Result<JiebaWorker> {
    JiebaWorker::new(WorkerConfig {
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
    })
}

/// Check whether a native worker handle still points to a live worker.
///
/// External pointers are not serializable: after `saveRDS()`/`readRDS()`,
/// `save()`/`load()`, or a session restart, the restored handle is null.
///
/// @param ptr The `ptr` element of a `jieba_worker` object.
///
/// @return `TRUE` if `ptr` is a non-null external pointer, otherwise `FALSE`.
/// @noRd
/// @keywords internal
#[extendr]
fn worker_ptr_is_valid(ptr: Robj) -> bool {
    if ptr.rtype() != Rtype::ExternalPtr {
        return false;
    }
    // SAFETY: `ptr` is an EXTPTRSXP (checked above); reading its address does
    // not dereference it.
    let addr = unsafe { extendr_api::R_ExternalPtrAddr(ptr.get()) };
    !addr.is_null()
}

/// Segment text with an internal native worker.
///
/// Internal bridge used by `segment()` to segment a single UTF-8 string.
///
/// @param text Character scalar containing the input text.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
///
/// @return A character vector of segmented tokens.
/// @noRd
/// @keywords internal
#[extendr]
fn segment_worker(text: &str, worker: &JiebaWorker) -> Result<Strings> {
    let text = prepare_text(text, worker.keep_symbols);
    let tokens = worker.segment_text(&text)?;
    Ok(Strings::from_values(tokens))
}

/// Segment multiple strings with an internal native worker.
///
/// Internal bridge used by `segment()` to segment many UTF-8 strings.
///
/// @param texts Character vector containing the input strings.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
///
/// @return A list of character vectors, one per input string.
/// @noRd
/// @keywords internal
#[extendr]
fn segment_batch_worker(texts: Strings, worker: &JiebaWorker) -> Result<List> {
    let texts_vec: Vec<&str> = texts.iter().map(|s| s.as_ref()).collect();
    let prepared = prepare_texts(&texts_vec, worker.keep_symbols);
    let prepared: Vec<&str> = prepared.iter().map(AsRef::as_ref).collect();
    let results = worker
        .segment_texts(&prepared)?
        .into_iter()
        .map(Strings::from_values);
    Ok(List::from_values(results))
}

/// Tag text with an internal native worker.
///
/// Internal bridge used by [tagging()] to tag a single UTF-8 string.
///
/// @param text Character scalar containing the input text.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
///
/// @return A named list with `term` and `tag` vectors.
/// @noRd
/// @keywords internal
#[extendr]
fn tagging_worker(text: &str, worker: &JiebaWorker) -> Result<List> {
    let text = prepare_text(text, worker.keep_symbols);
    let records = worker.tag_text(&text)?;
    Ok(list!(
        term = Strings::from_values(records.iter().map(|record| record.word)),
        tag = Strings::from_values(records.iter().map(|record| record.tag))
    ))
}

/// Tag multiple strings with an internal native worker.
///
/// Internal bridge used by `tagging()` to tag many UTF-8 strings.
///
/// @param texts Character vector containing the input strings.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
///
/// @return A list where each element is a named list with `term` and `tag`
///   vectors.
/// @noRd
/// @keywords internal
#[extendr]
fn tagging_batch_worker(texts: Strings, worker: &JiebaWorker) -> Result<List> {
    let texts_vec: Vec<&str> = texts.iter().map(|s| s.as_ref()).collect();
    let prepared = prepare_texts(&texts_vec, worker.keep_symbols);
    let prepared: Vec<&str> = prepared.iter().map(AsRef::as_ref).collect();
    let results = worker.tag_texts(&prepared)?;
    let values = results.into_iter().map(|records| {
        list!(
            term = Strings::from_values(records.iter().map(|record| record.word)),
            tag = Strings::from_values(records.iter().map(|record| record.tag))
        )
    });
    Ok(List::from_values(values))
}

/// Extract keywords with an internal native worker.
///
/// Internal bridge used by [keywords()] to extract TF-IDF keywords from a
/// single UTF-8 string.
///
/// @param text Character scalar containing the input text.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
/// @param format Character scalar: `"vector"`, `"data.frame"`, or `"legacy"`,
///   validated by the R caller.
///
/// @return The document's keywords in `format`.
/// @noRd
/// @keywords internal
#[extendr]
fn keywords_worker(text: &str, worker: &JiebaWorker, format: &str) -> Result<Robj> {
    let text = prepare_text(text, worker.keep_symbols);
    let records = worker.extract_keywords(&text)?;
    keywords::keywords_to_r(&records, KeywordFormat::from_r(format)?)
}

/// Extract TF-IDF keywords from multiple strings with an internal native worker.
///
/// Internal bridge used by [keywords()] to extract keywords from many UTF-8
/// strings in parallel.
///
/// @param texts Character vector containing the input strings.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
/// @param format Character scalar: `"vector"`, `"data.frame"`, or `"legacy"`,
///   validated by the R caller.
/// @param flatten Logical scalar. `TRUE` combines all documents into one
///   result; `FALSE` returns a list with one result per document.
///
/// @return A list with one result per document in `format`, or one
///   combined result when `flatten` is `TRUE` (a data frame gains a
///   leading `doc_id` column).
/// @noRd
/// @keywords internal
#[extendr]
fn keywords_batch_worker(
    texts: Strings,
    worker: &JiebaWorker,
    format: &str,
    flatten: bool,
) -> Result<Robj> {
    let texts_vec: Vec<&str> = texts.iter().map(|s| s.as_ref()).collect();
    let prepared = prepare_texts(&texts_vec, worker.keep_symbols);
    let prepared: Vec<&str> = prepared.iter().map(AsRef::as_ref).collect();
    let results = worker.extract_keywords_batch(&prepared)?;
    keywords::keyword_batch_to_r(&results, KeywordFormat::from_r(format)?, flatten)
}

/// Extract TextRank keywords with an internal native worker.
///
/// Internal bridge used by [textrank()] to extract TextRank keywords from a
/// single UTF-8 string.
///
/// @param text Character scalar containing the input text.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
/// @param format Character scalar: `"vector"`, `"data.frame"`, or `"legacy"`,
///   validated by the R caller.
///
/// @return The document's keywords in `format`.
/// @noRd
/// @keywords internal
#[extendr]
fn textrank_worker(text: &str, worker: &JiebaWorker, format: &str) -> Result<Robj> {
    let text = prepare_text(text, worker.keep_symbols);
    let records = worker.extract_textrank(&text)?;
    keywords::keywords_to_r(&records, KeywordFormat::from_r(format)?)
}

/// Extract TextRank keywords from multiple strings with an internal native
/// worker.
///
/// Internal bridge used by [textrank()] to extract keywords from many UTF-8
/// strings in parallel.
///
/// @param texts Character vector containing the input strings.
/// @param worker A native `JiebaWorker` handle created by the internal worker
///   constructor.
/// @param format Character scalar: `"vector"`, `"data.frame"`, or `"legacy"`,
///   validated by the R caller.
/// @param flatten Logical scalar. `TRUE` combines all documents into one
///   result; `FALSE` returns a list with one result per document.
///
/// @return A list with one result per document in `format`, or one
///   combined result when `flatten` is `TRUE` (a data frame gains a
///   leading `doc_id` column).
/// @noRd
/// @keywords internal
#[extendr]
fn textrank_batch_worker(
    texts: Strings,
    worker: &JiebaWorker,
    format: &str,
    flatten: bool,
) -> Result<Robj> {
    let texts_vec: Vec<&str> = texts.iter().map(|s| s.as_ref()).collect();
    let prepared = prepare_texts(&texts_vec, worker.keep_symbols);
    let prepared: Vec<&str> = prepared.iter().map(AsRef::as_ref).collect();
    let results = worker.extract_textrank_batch(&prepared)?;
    keywords::keyword_batch_to_r(&results, KeywordFormat::from_r(format)?, flatten)
}

/// Add user-defined words with an internal native worker.
///
/// Internal bridge used by [new_user_word()] to mutate an existing native
/// worker in place.
///
/// @param worker A mutable native `JiebaWorker` handle.
/// @param words Character vector of custom words.
/// @param tags Character vector of tags aligned with `words`.
/// @param freq Optional integer vector of frequencies aligned with `words`.
///
/// @return `NULL`, invisibly, after the worker has been updated.
/// @noRd
/// @keywords internal
#[extendr]
fn add_user_words(
    worker: &mut JiebaWorker,
    words: Strings,
    tags: Strings,
    freq: Nullable<Integers>,
) {
    worker.add_user_words(&words, &tags, &freq);
}

/// Import an input-method dictionary into an existing native jieba worker.
///
/// Internal bridge used by `import_cidian()` to parse a supported input-method
/// dictionary and add its words to an existing worker.
///
/// @param worker A mutable native `JiebaWorker` handle.
/// @param path Character scalar containing the input-method dictionary path.
/// @param format Character scalar identifying the parser to use.
/// @param tag Optional character scalar containing the tag assigned to every
///   imported word. `NULL` leaves the tag empty.
///
/// @return `NULL`, invisibly, after the worker has been updated.
/// @noRd
/// @keywords internal
#[extendr]
fn import_cidian_worker(
    worker: &mut JiebaWorker,
    path: &str,
    format: &str,
    tag: Option<&str>,
) -> Result<()> {
    worker.import_cidian(path, format, tag)
}

/// Read an input-method dictionary through the internal native bridge.
///
/// Internal bridge used by `read_cidian()` to parse a supported input-method
/// dictionary and return its entries and coding components.
///
/// @param path Character scalar containing the input-method dictionary path.
/// @param format Character scalar identifying the parser to use.
///
/// @return A named list with `entry` and `code` character vectors.
/// @noRd
/// @keywords internal
#[extendr]
fn read_cidian_worker(path: &str, format: &str) -> Result<List> {
    let (entries, codes) = cidian::read_cidian(path, format)?;
    Ok(list!(
        entry = Strings::from_values(entries),
        code = Strings::from_values(codes)
    ))
}

/// Count n-grams through the internal native bridge.
///
/// Internal bridge used by `count_ngrams()` to count contiguous n-grams of
/// each requested size.
///
/// @param docs List of UTF-8 character vectors, one per document. `NA`
///   tokens break n-grams.
/// @param sizes Integer vector of unique positive n-gram sizes.
/// @param sep Character scalar inserted between tokens of an n-gram.
/// @param sort Logical scalar. When `TRUE`, rows are stably sorted by
///   decreasing count.
///
/// @return A named list with `term`, `n`, and `count` vectors, ordered by
///   size (as given) and then by first appearance, or by decreasing count
///   with ties in that order when `sort` is `TRUE`.
/// @noRd
/// @keywords internal
#[extendr]
fn count_ngrams_worker(docs: List, sizes: Integers, sep: &str, sort: bool) -> Result<List> {
    let table = ngrams::count_ngrams_table(&docs, &sizes, sep, sort)?;
    Ok(list!(
        term = Strings::from_values(table.terms),
        n = Integers::from_values(table.n),
        count = Integers::from_values(table.counts)
    ))
}

extendr_module! {
    mod jieba_rs;

    // Main worker functions.
    fn new_worker;
    fn worker_ptr_is_valid;
    fn segment_worker;
    fn segment_batch_worker;
    fn tagging_worker;
    fn tagging_batch_worker;
    fn keywords_worker;
    fn keywords_batch_worker;
    fn textrank_worker;
    fn textrank_batch_worker;

    // Specialized functions.
    fn add_user_words;
    fn import_cidian_worker;
    fn read_cidian_worker;
    fn count_ngrams_worker;
}
