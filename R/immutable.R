# Block modifying jieba_worker objects with `$<-` and `[[<-`.
#
# A worker's settings live in its native Rust worker and are fixed when
# worker() creates it. The R object only holds a handle to it and a copy of
# the settings for print(), so assigning into the R object would silently
# change nothing, or break the worker.

#' @export
`$<-.jieba_worker` <- function(x, name, value) {
  abort_modify_worker()
}

#' @export
`[[<-.jieba_worker` <- function(x, i, ..., value) {
  abort_modify_worker()
}

abort_modify_worker <- function() {
  cli::cli_abort(
    c(
      "A {.cls jieba_worker} object cannot be modified.",
      i = "Its settings are fixed when it is created. Create a new worker with {.fn worker} instead.",
      i = "To add words to its dictionary, use {.fn new_user_word}."
    ),
    call = NULL
  )
}
