# get_idf(): build an IDF dictionary from segmented documents, optionally
# writing it in the format that worker(idf = ...) reads.

#' Generate IDF dict
#'
#' Generate IDF dict from a list of documents.
#'
#' @details
#' Input list contains multiple character vectors with words,
#' and each vector represents a document.
#'
#' Stop words will be removed from the result.
#'
#' If path is not NULL, it will write the result to the path.
#'
#' @param x a list of character vectors. Each vector represents a document of
#'   already-segmented words.
#' @param ... Must be empty. This enforces that optional arguments such as
#'   `stop_word`, `stop_word_file`, and `path` are supplied with explicit names.
#' @param stop_word Optional character vector of stop words supplied directly.
#' @param stop_word_file Optional file path containing one stop word per line.
#' @param path Optional output file path. When `NULL`, a data frame is returned.
#'   Otherwise, the result is written to the file as `word idf_value` per line
#'   (the format expected by `worker(type = "keywords", idf = ...)`) and the
#'   path is returned invisibly.
#'
#' @return A data frame with `name` and `count` columns, or a file path
#'   (invisibly) when `path` is supplied.
#'
#' @examples
#' get_idf(list(c("abc", "def"),c("abc", " ")))
#' @importFrom utils write.table
#' @export
get_idf <- function(
  x,
  ...,
  stop_word = NULL,
  stop_word_file = NULL,
  path = NULL
) {
  rlang::check_dots_empty()

  if (!rlang::is_list(x)) {
    cli::cli_abort("{.arg x} must be a list of character vectors.")
  }

  if (!is.null(path) && !rlang::is_string(path)) {
    cli::cli_abort(
      "{.arg path} must be `{.val NULL}` or a single file path string."
    )
  }

  n_docs <- length(x)
  if (n_docs == 0L) {
    cli::cli_abort("{.arg x} must contain at least one document.")
  }

  # Validate that every element is a character vector and strip non-words
  # (NA / empty string) up front so they never enter the document-frequency
  # count. UTF-8 normalize for a consistent vocabulary.
  if (!all(vapply(x, rlang::is_character, logical(1)))) {
    cli::cli_abort("Every element of {.arg x} must be a character vector.")
  }
  # Collect each document's unique words, then concatenate once; growing a
  # vector inside the loop would be quadratic in the number of documents.
  doc_words <- lapply(x, function(doc) {
    doc <- enc2utf8(doc)
    unique(doc[!is.na(doc) & nzchar(doc)])
  })
  all_words <- unlist(doc_words, use.names = FALSE)

  if (length(all_words) == 0L) {
    result <- data.frame(name = character(), count = double())
  } else {
    # Count document frequency per word via match + tabulate.
    uwords <- unique(all_words)
    df_counts <- tabulate(match(all_words, uwords), nbins = length(uwords))

    # idf = log(N / df)
    idf <- log(n_docs / df_counts)

    result <- data.frame(
      name = uwords,
      count = idf,
      stringsAsFactors = FALSE
    )
  }

  # Remove stop words from the result.
  stop_words <- normalize_stop_words(stop_word, stop_word_file)
  if (length(stop_words) && nrow(result)) {
    keep <- !result$name %in% stop_words
    result <- result[keep, , drop = FALSE]
  }

  if (is.null(path)) {
    return(result)
  }

  if (!nzchar(path)) {
    cli::cli_abort("{.arg path} must not be an empty string.")
  }

  # IDF files are whitespace-separated `word idf_value` lines, so a word that
  # contains whitespace cannot be represented and would make the file
  # unreadable by `worker(idf = ...)`.
  has_space <- grepl("(*UCP)\\s", result$name, perl = TRUE)
  if (any(has_space)) {
    bad_words <- result$name[has_space]
    cli::cli_abort(
      c(
        "Cannot write words containing whitespace to an IDF file.",
        "x" = "Found {length(bad_words)} such word{?s}: {.val {bad_words}}.",
        "i" = "Remove them from {.arg x} first, for example with {.fn filter_segment}."
      )
    )
  }

  write.table(
    result,
    file = path,
    sep = " ",
    row.names = FALSE,
    col.names = FALSE,
    quote = FALSE
  )

  invisible(path)
}
