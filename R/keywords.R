# TF-IDF keyword extraction: keywords(), keywords_batch(), and keywords_df(),
# plus the input check and result formatting shared with textrank().

#' Extract keywords from text
#'
#' Extract TF-IDF keywords from one or more in-memory strings with a keyword
#' worker created by [worker()]. This is separate from [textrank()], which uses
#' TextRank weighting.
#'
#' @details
#' Each string is treated as one document, and up to `topn` keywords (see
#' [worker()]) are extracted from each document independently. Multiple
#' strings are processed in parallel.
#'
#' `format` controls the shape of each single-document result:
#' - `"vector"`: a named numeric vector of weights, named by keyword.
#' - `"data.frame"`: a data frame with `term` and `weight` columns.
#' - `"legacy"`: the old `jiebaR` layout with keyword values and weights in
#'   `names()`.
#'
#' When `code` contains multiple strings, `batch` controls how the
#' per-document results are aggregated:
#' - `"list"`: one single-document result per input string.
#' - `"flatten"`: concatenate all results into one. `"vector"`/`"legacy"`
#'   produce one named vector, while `"data.frame"` produces a combined data
#'   frame with a leading `doc_id` column.
#'
#' A single input string always returns a single-document result, and `batch`
#' is ignored after being validated.
#'
#' @param code A non-empty character vector to analyze. Each string is one
#'   document.
#' @param jiebar A `jieba_worker` object created with `worker(type = "keywords")`.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `format` and `batch` are supplied with explicit names.
#' @param format Output format for each document. `"vector"` returns a named
#'   numeric vector, `"data.frame"` returns a data frame with `term` and
#'   `weight` columns, and `"legacy"` returns the old `jiebaR` style character
#'   vector with weights in `names()`. Default is `"vector"`.
#' @param batch Aggregation mode for multi-string input. Must be one of
#'   `"list"` or `"flatten"`. Default is `"list"`.
#'
#' @return Keyword results in the requested format.
#' @examples
#' keys <- worker(type = "keywords", topn = 2)
#' text1 <- "\u5317\u4eac\u70e4\u9e2d\u771f\u597d\u5403\uff0c\u5317\u4eac\u70e4\u9e2d"
#' text2 <- "\u7ebd\u7ea6\u7684\u5929\u6c14\u771f\u597d\uff0c\u7ebd\u7ea6\u7684\u5929\u6c14"
#' keywords(text1, keys)
#' keywords(c(text1, text2), keys)
#' keywords(c(text1, text2), keys, format = "data.frame", batch = "flatten")
#' @export
keywords <- function(
  code,
  jiebar,
  ...,
  format = c("vector", "data.frame", "legacy"),
  batch = c("list", "flatten")
) {
  rlang::check_dots_empty()

  format <- rlang::arg_match(format)
  batch <- rlang::arg_match(batch)

  if (!inherits(jiebar, "jieba_keywords")) {
    cli::cli_abort(
      '{.arg jiebar} must be a {.cls jieba_keywords} object created with {.code worker(type = "keywords")}.'
    )
  }

  .check_keywords_code(code)
  code <- enc2utf8(code)

  is_single <- length(code) == 1L
  result <- if (is_single) {
    keywords_worker(code[[1]], worker_ptr(jiebar))
  } else {
    keywords_batch_worker(code, worker_ptr(jiebar))
  }

  .format_keywords(result, format, batch, is_single)
}

#' Extract keywords from a batch of strings
#'
#' Convenience wrapper around [keywords()] for multi-string input. When
#' `batch` is not supplied, `keywords_batch()` returns list output.
#'
#' @details
#' Each string is one document; documents are processed in parallel and up
#' to `topn` keywords are extracted from each one. The returned object depends
#' on both `format` and `batch`:
#' - `batch = "list"`: one single-document keyword result per input string.
#' - `batch = "flatten"`: all results concatenated. `"vector"`/`"legacy"`
#'   produce one named vector, while `"data.frame"` produces a combined data
#'   frame with a leading `doc_id` column.
#'
#' @param texts A non-empty character vector to analyze.
#' @param jiebar A `jieba_worker` object created with `worker(type = "keywords")`.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `format` and `batch` are supplied with explicit names.
#' @param format Output format for each document. Must be one of `"vector"`,
#'   `"data.frame"`, or `"legacy"`.
#' @param batch Aggregation mode. Must be one of `"list"` or `"flatten"`.
#'
#' @return Keyword results in the requested format.
#' @examples
#' keys <- worker(type = "keywords", topn = 2)
#' texts <- c(
#'   "\u5317\u4eac\u70e4\u9e2d\u771f\u597d\u5403\uff0c\u5317\u4eac\u70e4\u9e2d",
#'   "\u7ebd\u7ea6\u7684\u5929\u6c14\u771f\u597d\uff0c\u7ebd\u7ea6\u7684\u5929\u6c14"
#' )
#' keywords_batch(texts, keys)
#' keywords_batch(texts, keys, format = "data.frame", batch = "flatten")
#' @export
keywords_batch <- function(
  texts,
  jiebar,
  ...,
  format = c("vector", "data.frame", "legacy"),
  batch = c("list", "flatten")
) {
  rlang::check_dots_empty()

  format <- rlang::arg_match(format)
  batch <- rlang::arg_match(batch)

  keywords(texts, jiebar, format = format, batch = batch)
}

#' Extract keywords as a data frame
#'
#' Convenience wrapper around [keywords()] that always returns a data frame with
#' `term` and `weight` columns.
#'
#' @details
#' For multiple input strings, the results are combined into one data frame
#' with an additional leading `doc_id` column, as with
#' `keywords(x, jiebar, format = "data.frame", batch = "flatten")`.
#'
#' @param x A non-empty character vector to analyze.
#' @param jiebar A `jieba_worker` object created with `worker(type = "keywords")`.
#' @param ... Must be empty. This prevents accidental unused arguments.
#'
#' @return A data frame with `term` and `weight` columns, plus a leading
#'   `doc_id` column for multi-string input.
#' @export
keywords_df <- function(x, jiebar, ...) {
  rlang::check_dots_empty()

  keywords(x, jiebar, format = "data.frame", batch = "flatten")
}
