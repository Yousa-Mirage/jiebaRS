# freq(): count how often each word occurs in a character vector.

#' The frequency of words
#'
#' This function returns the frequency of words.
#'
#' @param x A character vector of words.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `sort` are supplied with explicit names.
#' @param sort Whether to sort the result by descending frequency. The default
#'   `FALSE` keeps the first-appearance order.
#'
#' @return A data frame with `char` and `freq` columns.
#' @examples
#' freq(c("b", "a", "b", "c", "a"))
#' freq(c("b", "a", "b", "c", "a"), sort = TRUE)
#' @export
freq <- function(x, ..., sort = FALSE) {
  rlang::check_dots_empty()

  if (!rlang::is_character(x)) {
    cli::cli_abort("{.arg x} must be a character vector.")
  }

  if (!rlang::is_bool(sort)) {
    cli::cli_abort("{.arg sort} must be `TRUE` or `FALSE`.")
  }

  x <- enc2utf8(x)

  chars <- unique(x)
  counts <- tabulate(match(x, chars), nbins = length(chars))

  if (isTRUE(sort) && length(counts) > 1L) {
    ord <- order(counts, decreasing = TRUE, method = "radix")
    chars <- chars[ord]
    counts <- counts[ord]
  }

  data.frame(
    char = chars,
    freq = counts
  )
}
