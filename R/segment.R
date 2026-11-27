# Segmentation: segment() and segment_batch() split text into tokens with a
# segmentation worker.

#' Segment text with a jieba worker
#'
#' Segment one or more strings with a `jieba_worker` created by [worker()].
#'
#' @details
#' For a single input string, `segment()` always returns a character vector of
#' segmented tokens.
#'
#' When the worker was created with `symbol = TRUE`, symbol-like characters are
#' retained during preprocessing. For example, `AK-47`, `N95`, `X-900`, and
#' `4.55` remain intact. With `symbol = FALSE` (the default), non-letter,
#' non-number, and non-mark characters are replaced with spaces before
#' segmentation, so the same input is returned as `AK`, `47`, `N95`, `X`,
#' `900`, `4`, and `55`.
#'
#' In the current release benchmarks on the bundled *Fortress Besieged* and
#' *Dream of the Red Chamber* texts, `jiebaRS::segment()` is about **1.7x to
#' 1.9x faster** than `jiebaR::segment()` when each novel is segmented as one
#' long string. When the input is many short strings segmented in parallel,
#' `jiebaRS::segment()` reaches about **7x to 12x speedup** over `jiebaR`.
#'
#' For very long texts, splitting into about **32 to 128 chunks** before
#' segmentation is recommended for good throughput.
#'
#' For multiple input strings, the argument `batch` controls how the
#' per-string token vectors are aggregated:
#' - `"list"`: one character vector per input string.
#' - `"data.frame"`: a data frame with `doc_id` and `word` columns.
#' - `"flatten"`: all token vectors concatenated into one character vector.
#'
#' When `batch` is omitted, `jiebaRS` returns list output for multi-string
#' input.
#'
#' @param x A character vector to segment.
#' @param worker A `jieba_worker` object.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `batch` are supplied with explicit names.
#' @param batch Batch aggregation mode for **multi-string input**. Must be
#' one of `"list"`, `"data.frame"`, or `"flatten"`. The default is `"list"`.
#' @param code,jiebar `r lifecycle::badge("deprecated")` Use `x` and `worker`
#'   instead.
#'
#' @return Segmented tokens in the requested aggregation form.
#' @examples
#' seg <- worker()
#' text1 <- "\u5357\u4eac\u5e02\u957f\u6c5f\u5927\u6865"
#' text2 <- "\u8fd9\u662f\u4e00\u4e2a\u6d4b\u8bd5"
#' segment(text1, seg)
#' segment(c(text1, text2), seg, batch = "list")
#' segment(c(text1, text2), seg, batch = "data.frame")
#' @export
segment <- function(
  x,
  worker,
  ...,
  batch = c("list", "data.frame", "flatten"),
  code = deprecated(),
  jiebar = deprecated()
) {
  rlang::check_dots_empty()
  if (
    !missing(code) ||
      !missing(jiebar) ||
      missing(x) ||
      missing(worker)
  ) {
    args <- resolve_renamed_args(
      x,
      worker,
      old_x = code,
      old_second = jiebar,
      fn = "segment",
      old_x_name = "code",
      second_name = "worker",
      old_second_name = "jiebar"
    )
    x <- args$x
    worker <- args$second
  }

  if (!inherits(worker, "jieba_segmenter")) {
    cli::cli_abort("{.arg worker} must be a {.cls jieba_segmenter} object.")
  }

  if (!rlang::is_character(x) || anyNA(x) || rlang::is_empty(x)) {
    cli::cli_abort(
      "{.arg x} must be a non-empty character vector without missing values."
    )
  }

  batch <- if (!missing(batch)) rlang::arg_match(batch) else "list"

  x <- enc2utf8(x)

  if (length(x) == 1L) {
    return(segment_worker(x[[1]], worker_ptr(worker)))
  }

  result <- segment_batch_worker(x, worker_ptr(worker))

  switch(
    batch,
    "list" = result,
    "data.frame" = data.frame(
      doc_id = rep.int(seq_along(result), lengths(result)),
      word = unlist(result, use.names = FALSE)
    ),
    "flatten" = unlist(result, use.names = FALSE)
  )
}

#' Segment a batch of strings
#'
#' Convenience wrapper around [segment()] for multi-string input. When
#' `batch` is omitted, `segment_batch()` will return **list** output by default.
#'
#' @details
#' `segment_batch()` is a convenience wrapper around [segment()] for explicit
#' batch processing. It always treats `x` as multi-string input. The
#' returned object depends on `batch`:
#' - `"list"`: one character vector per input string.
#' - `"data.frame"`: a data frame with `doc_id` and `word` columns.
#' - `"flatten"`: one concatenated character vector.
#'
#' In the current release benchmarks on the bundled *Fortress Besieged* and
#' *Dream of the Red Chamber* texts, batch segmentation reaches about **7x to
#' 12x speedup** over the comparable `jiebaR` workflow on many-string inputs.
#' For very long texts, splitting into about **32 to 128 chunks** before calling
#' `segment_batch()` is recommended for good throughput.
#'
#' @param x A character vector of strings to segment.
#' @param worker A `jieba_worker` object.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `batch` are supplied with explicit names.
#' @param batch Batch aggregation mode. Must be one of `"list"`,
#'   `"data.frame"`, or `"flatten"`. The default is `"list"`.
#' @param texts,jiebar `r lifecycle::badge("deprecated")` Use `x` and `worker`
#'   instead.
#'
#' @return Segmented tokens in the requested aggregation form.
#' @examples
#' seg <- worker()
#' texts <- c("\u5357\u4eac\u5e02\u957f\u6c5f\u5927\u6865", "\u8fd9\u662f\u4e00\u4e2a\u6d4b\u8bd5")
#' segment_batch(texts, seg)
#' segment_batch(texts, seg, batch = "flatten")
#' @export
segment_batch <- function(
  x,
  worker,
  ...,
  batch = c("list", "data.frame", "flatten"),
  texts = deprecated(),
  jiebar = deprecated()
) {
  rlang::check_dots_empty()
  if (
    !missing(texts) ||
      !missing(jiebar) ||
      missing(x) ||
      missing(worker)
  ) {
    args <- resolve_renamed_args(
      x,
      worker,
      old_x = texts,
      old_second = jiebar,
      fn = "segment_batch",
      old_x_name = "texts",
      second_name = "worker",
      old_second_name = "jiebar"
    )
    x <- args$x
    worker <- args$second
  }

  batch <- rlang::arg_match(batch)
  segment(x, worker, batch = batch)
}
