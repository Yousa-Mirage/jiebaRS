# Internal helpers shared across the package: stop-word normalization and
# validation of a worker's native handle.

# Validate and normalize a list of stop words.
normalize_stop_words <- function(
  stop_word = NULL,
  stop_word_file = NULL,
  call = rlang::caller_env()
) {
  if (is.null(stop_word) && is.null(stop_word_file)) {
    return(character())
  }

  if (!is.null(stop_word) && !rlang::is_character(stop_word)) {
    cli::cli_abort("{.arg stop_word} must be `NULL` or a character vector.")
  }

  if (looks_like_stop_word_file(stop_word)) {
    cli::cli_warn(
      c(
        "{.arg stop_word} looks like a file path: {.val {stop_word}}.",
        "i" = "{.arg stop_word} takes the stop words themselves in {.pkg jiebaRS}.",
        "i" = "To read stop words from a file, pass its path to
          {.arg stop_word_file} instead."
      ),
      call = call
    )
  }

  if (!is.null(stop_word_file)) {
    if (!rlang::is_string(stop_word_file)) {
      cli::cli_abort(
        "{.arg stop_word_file} must be `NULL` or a single file path string."
      )
    }

    if (!file.exists(stop_word_file)) {
      cli::cli_abort("{.arg stop_word_file} must point to an existing file.")
    }
  }

  words <- if (is.null(stop_word)) character() else stop_word

  if (!is.null(stop_word_file)) {
    stop_words_from_file <- readLines(
      stop_word_file,
      warn = FALSE,
      encoding = "UTF-8"
    )
    words <- c(words, stop_words_from_file)
  }

  if (length(words) == 0L) {
    return(character())
  }

  words <- enc2utf8(words)
  words <- trimws(words)
  words <- words[!is.na(words) & nzchar(words)]
  unique(words)
}

# Whether `x` is a single string that looks like a stop-word file.
# In `jiebaR`, `stop_word` took a file path, so old code may still pass one.
looks_like_stop_word_file <- function(x) {
  rlang::is_string(x) &&
    (grepl("^.+\\.(txt|dic|dict|utf8|csv|tsv)$", x, ignore.case = TRUE) ||
      (file.exists(x) && !dir.exists(x)))
}

# Return the native handle of a `jieba_worker`, or abort with a clear message
# when the handle is no longer usable.
worker_ptr <- function(
  worker,
  arg = rlang::caller_arg(worker),
  call = rlang::caller_env()
) {
  ptr <- worker$ptr
  if (!worker_ptr_is_valid(ptr)) {
    cli::cli_abort(
      c(
        "{.arg {arg}} is no longer a usable worker.",
        "x" = "Its native handle is invalid, which happens after the worker is
          restored by {.fn readRDS}, {.fn load}, or a saved workspace.",
        "i" = "Workers cannot be serialized; create a new one with
          {.fn worker}."
      ),
      call = call
    )
  }
  ptr
}

# Helpers for `keywords` and `textrank` ----------------------------------

# Shape one document's keyword results.
.format_keywords_one <- function(terms, weights, format) {
  switch(
    format,
    "vector" = stats::setNames(weights, terms),
    "data.frame" = data.frame(
      term = terms,
      weight = weights
    ),
    "legacy" = stats::setNames(terms, sprintf("%.17g", weights))
  )
}

# Shape the native result of a single or batch keyword extraction.
# `result` is a `keyword`/`weight` list for single input, or a list of them
# for batch input.
.format_keywords <- function(result, format, batch, is_single) {
  if (is_single) {
    return(.format_keywords_one(result$keyword, result$weight, format))
  }

  if (identical(batch, "list")) {
    return(lapply(result, function(x) {
      .format_keywords_one(x$keyword, x$weight, format)
    }))
  }

  terms_list <- lapply(result, .subset2, "keyword")
  all_terms <- unlist(terms_list, use.names = FALSE)
  all_weights <- unlist(lapply(result, .subset2, "weight"), use.names = FALSE)

  if (identical(format, "data.frame")) {
    return(data.frame(
      doc_id = rep.int(seq_along(result), lengths(terms_list)),
      term = all_terms,
      weight = all_weights
    ))
  }

  .format_keywords_one(all_terms, all_weights, format)
}

.check_keywords_code <- function(code, call = rlang::caller_env()) {
  if (!rlang::is_character(code) || anyNA(code) || rlang::is_empty(code)) {
    cli::cli_abort(
      "{.arg code} must be a non-empty character vector without missing values.",
      call = call
    )
  }
}
