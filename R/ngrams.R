# count_ngrams(): count contiguous n-grams in segmented text.

.validate_ngrams_input <- function(x, call = rlang::caller_env()) {
  if (rlang::is_character(x)) {
    return(list(enc2utf8(x)))
  }

  if (is.list(x) && all(vapply(x, is.character, logical(1)))) {
    return(lapply(x, enc2utf8))
  }

  cli::cli_abort(
    "{.arg x} must be a character vector or a list of character vectors.",
    call = call
  )
}

# Validate `n` and return its unique values as an integer vector.
.validate_ngrams_n <- function(n, call = rlang::caller_env()) {
  if (!rlang::is_integerish(n, finite = TRUE) || rlang::is_empty(n)) {
    cli::cli_abort("{.arg n} must be a non-empty integer vector.", call = call)
  }
  if (any(n < 1)) {
    cli::cli_abort("{.arg n} must contain positive integers only.", call = call)
  }
  if (any(n > .Machine$integer.max)) {
    cli::cli_abort(
      "{.arg n} must not exceed {(.Machine$integer.max)}.",
      call = call
    )
  }

  unique(as.integer(n))
}

#' Count n-grams from segmented text
#'
#' @description
#' Count contiguous n-grams from a segmented character vector or from each
#' element of a list of segmented character vectors.
#'
#' @details
#' Use `n` to select one or more n-gram sizes, and `sep` to control how tokens
#' are joined in the returned term labels.
#'
#' Missing tokens (`NA`) act as gaps: any n-gram that would include an `NA`
#' token is skipped, so tokens on either side of a missing value are never
#' joined.
#'
#' @param x A character vector of tokens or a list of character vectors.
#' @param ... Must be empty. This enforces that optional arguments such as `n`,
#'   `sep`, `sort`, and `format` are supplied with explicit names.
#' @param n A positive integer or integer vector giving the n-gram sizes to
#'   count. The default is `2`. If `n` is a integer vector of length > 1,
#'   n-grams of all specified sizes will be counted.
#' @param sep Separator inserted between tokens when constructing the n-gram
#'   label. The default is `" "`, a single space.
#' @param sort Whether to sort results by descending frequency. The default
#'   is `TRUE`. If `FALSE`, results keep first-appearance order within each
#'   requested n.
#' @param format Output format. `"data.frame"` returns a data frame with
#'   `term`, `n`, and `count` columns. `"vector"` returns a named integer
#'   vector using the n-gram terms as names.
#'
#' @return N-gram counts in the requested format.
#' @examples
#' count_ngrams(c("\u6211", "\u7231", "R"), n = 2)
#' count_ngrams(c("\u6211", "\u7231", "R"), n = 1:2, format = "data.frame")
#' count_ngrams(c("a", "b", "b", "b", "a"), n = 1, sort = FALSE)
#' count_ngrams(list(c("a", "b", "c"), c("a", "b")), n = 2)
#' @export
count_ngrams <- function(
  x,
  ...,
  n = 2,
  sep = " ",
  sort = TRUE,
  format = c("data.frame", "vector")
) {
  rlang::check_dots_empty()

  if (!rlang::is_bool(sort)) {
    cli::cli_abort("{.arg sort} must be a single `TRUE` or `FALSE` value.")
  }

  sep <- as.character(sep)
  if (!rlang::is_string(sep)) {
    cli::cli_abort("{.arg sep} must be a single string.")
  }
  sep <- enc2utf8(sep)

  format <- rlang::arg_match(format)

  docs <- .validate_ngrams_input(x)
  n_values <- .validate_ngrams_n(n)

  # Counted (and, if requested, stably sorted by decreasing count) in Rust;
  # otherwise ordered by size (as given) and then by first appearance.
  res <- count_ngrams_worker(docs, n_values, sep, sort)
  res <- new_df(term = res$term, n = res$n, count = res$count)

  switch(
    format,
    "data.frame" = res,
    "vector" = stats::setNames(res$count, res$term)
  )
}
