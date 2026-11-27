# Internal helpers shared across the package: stop-word normalization and
# validation of a worker's native handle.

# Build a data frame from equal-length, unnamed columns. Much faster than
# `data.frame()` because it skips all the checks and conversions.
new_df <- function(...) {
  cols <- list(...)
  n <- length(cols[[1L]])
  structure(
    cols,
    class = "data.frame",
    row.names = if (n > 0L) c(NA_integer_, -n) else integer()
  )
}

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
    "data.frame" = new_df(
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
    return(new_df(
      doc_id = rep.int(seq_along(result), lengths(terms_list)),
      term = all_terms,
      weight = all_weights
    ))
  }

  .format_keywords_one(all_terms, all_weights, format)
}

.check_keywords_code <- function(x, call = rlang::caller_env()) {
  if (!rlang::is_character(x) || anyNA(x) || rlang::is_empty(x)) {
    cli::cli_abort(
      "{.arg x} must be a non-empty character vector without missing values.",
      call = call
    )
  }
}

#' @importFrom lifecycle deprecated
NULL

# Resolve the first two arguments of a function whose argument names changed
# in jiebaRS 0.4.0 (for example `segment(code, jiebar)` became
# `segment(x, worker)`). The old names are kept after `...` with a
# `deprecated()` default and are passed through here unevaluated.
#
# lifecycle signals the deprecation; this helper adds what it does not do:
# - An old-style call such as `segment(code = text, seg)` puts `seg` into `x`,
#   the first positional slot. When the old first name is present and the
#   second argument is missing, `x` holds what the old signature would have
#   matched to the second argument, so it is moved there.
# - Supplying a new name together with its deprecated alias is an error
#   rather than silently preferring one of them.
#
# Returns a list with the resolved `x` and `second`.
resolve_renamed_args <- function(
  x,
  second,
  old_x = deprecated(),
  old_second = deprecated(),
  fn,
  old_x_name = NULL,
  second_name,
  old_second_name = NULL,
  call = rlang::caller_env(),
  user_env = rlang::caller_env(2)
) {
  has_x <- !missing(x)
  has_second <- !missing(second)
  has_old_x <- lifecycle::is_present(old_x)
  has_old_second <- lifecycle::is_present(old_second)

  if (has_old_x && has_x && !has_second && !has_old_second) {
    second <- x
    has_second <- TRUE
    has_x <- FALSE
  }

  rename <- function(old, new) {
    lifecycle::deprecate_warn(
      "0.4.0",
      sprintf("%s(%s)", fn, old),
      sprintf("%s(%s)", fn, new),
      user_env = user_env
    )
  }

  if (has_old_x) {
    if (has_x) {
      abort_both_names("x", old_x_name, call)
    }
    rename(old_x_name, "x")
    x <- old_x
    has_x <- TRUE
  }

  if (has_old_second) {
    if (has_second) {
      abort_both_names(second_name, old_second_name, call)
    }
    rename(old_second_name, second_name)
    second <- old_second
    has_second <- TRUE
  }

  if (!has_x) {
    cli::cli_abort(
      "{.arg x} is absent but must be supplied.",
      call = call
    )
  }
  if (!has_second) {
    cli::cli_abort(
      "{.arg {second_name}} is absent but must be supplied.",
      call = call
    )
  }

  list(x = x, second = second)
}

abort_both_names <- function(new, old, call) {
  cli::cli_abort(
    c(
      "Can't supply both {.arg {new}} and its deprecated alias {.arg {old}}.",
      "i" = "Use only {.arg {new}}."
    ),
    call = call
  )
}
