# filter_segment(): remove selected words from segmentation results.

#' Filter segmentation results
#'
#' Remove selected words from a segmented character vector or from each element
#' of a list of segmented character vectors.
#'
#' @details
#' This is a modern reimplementation of `jiebaR::filter_segment()` with the
#' same core filtering behavior under the default settings.
#'
#' In the reproducible benchmark, this version is about **110x** to **140x**
#' faster than `jiebaR::filter_segment()` on the tested workloads.
#'
#' @param x A character vector or a list of character vectors.
#' @param filter_words A character vector of words to remove.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `keep_na` are supplied with explicit names.
#' @param keep_na Whether to keep `NA` values in the returned result. The
#'   default `TRUE` matches `jiebaR::filter_segment()`.
#' @param input `r lifecycle::badge("deprecated")` Use `x`
#'   instead.
#'
#' @return An object with the same shape as `x`, with matching words
#'   removed.
#' @examples
#' filter_segment(c("abc", "def", " ", "."), c("abc"))
#' filter_segment(c("a", NA, "b", "a"), c("b"), keep_na = FALSE)
#' input <- list(
#'   c("\u6211", "\u662f", "\u6d4b\u8bd5"),
#'   c("\u6d4b\u8bd5", "\u6587\u672c", "\u6211")
#' )
#' filter_segment(input, "\u6211")
#' @export
filter_segment <- function(
  x,
  filter_words,
  ...,
  keep_na = TRUE,
  input = deprecated()
) {
  rlang::check_dots_empty()
  if (
    !missing(input) ||
      missing(x) ||
      missing(filter_words)
  ) {
    args <- resolve_renamed_args(
      x,
      filter_words,
      old_x = input,
      fn = "filter_segment",
      old_x_name = "input",
      second_name = "filter_words",
      old_second_name = NULL
    )
    x <- args$x
    filter_words <- args$second
  }

  if (!rlang::is_character(filter_words)) {
    cli::cli_abort("{.arg filter_words} must be a character vector.")
  }
  if (!rlang::is_bool(keep_na)) {
    cli::cli_abort("{.arg keep_na} must be a single `TRUE` or `FALSE` value.")
  }

  filter_words <- enc2utf8(filter_words)
  filter_words <- filter_words[!is.na(filter_words)]

  if (length(filter_words) == 0L) {
    return(x)
  }

  filter_one <- function(x) {
    x <- enc2utf8(x)
    x <- x[is.na(match(x, filter_words))]

    if (!isTRUE(keep_na)) {
      x <- x[!is.na(x)]
    }

    x
  }

  if (is.character(x)) {
    return(filter_one(x))
  }

  if (is.list(x) && all(vapply(x, is.character, logical(1)))) {
    # Matching each document rebuilds the hash table of `filter_words`, which
    # only matters when that table is large relative to the documents.
    one_pass <- length(x) > 0L &&
      2 * length(filter_words) * length(x) >= sum(lengths(x))
    if (one_pass && all(vapply(lapply(x, names), is.null, logical(1)))) {
      return(filter_documents(x, filter_words, keep_na))
    }
    return(lapply(x, filter_one))
  }

  cli::cli_abort(
    "{.arg x} must be a character vector or a list of character vectors."
  )
}

# Filter a list of unnamed character vectors in one pass.
filter_documents <- function(x, filter_words, keep_na) {
  words <- enc2utf8(unlist(x, use.names = FALSE))
  keep <- is.na(match(words, filter_words))
  if (!keep_na) {
    keep <- keep & !is.na(words)
  }

  doc <- rep.int(seq_along(x), lengths(x))
  groups <- structure(
    doc[keep],
    levels = as.character(seq_along(x)),
    class = "factor"
  )
  out <- split(words[keep], groups)
  names(out) <- names(x)
  out
}
