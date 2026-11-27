test_that("filter_segment removes words from a character vector", {
  input <- c("我", "是", "测试", "文本", "我")

  expect_identical(
    filter_segment(input, c("我", "你")),
    c("是", "测试", "文本")
  )
})

test_that("filter_segment removes words from each list element", {
  input <- list(
    c("我", "是", "测试", "文本"),
    c("测试", "文本", "我", "你")
  )

  expect_identical(
    filter_segment(input, c("我", "你")),
    list(
      c("是", "测试", "文本"),
      c("测试", "文本")
    )
  )
})

test_that("filter_segment ignores missing values in filter words", {
  input <- c("a", NA, "b", "a")

  expect_identical(
    filter_segment(input, c(NA, "b")),
    c("a", NA, "a")
  )
})

test_that("filter_segment can drop missing values from the result", {
  input <- c("a", NA, "b", "a")

  expect_identical(
    filter_segment(input, c(NA, "b"), keep_na = FALSE),
    c("a", "a")
  )
})

test_that("filter_segment returns input unchanged when filter_words is empty", {
  input <- list(c("a", "b"), c("c"))

  expect_identical(filter_segment(input, character()), input)
})

test_that("filter_segment snapshots invalid inputs", {
  expect_snapshot(
    filter_segment(1:3, "a"),
    error = TRUE
  )
  expect_snapshot(
    filter_segment(list(c("a"), 1:3), "a"),
    error = TRUE
  )
  expect_snapshot(
    filter_segment(c("a", "b"), 1:2),
    error = TRUE
  )
  expect_snapshot(
    filter_segment(c("a", NA), "a", keep_na = NA),
    error = TRUE
  )
})

test_that("filter_segment keeps the shape of a list of documents", {
  input <- list(
    first = c("a", "b", "a"),
    empty = character(),
    gone = c("a", "a"),
    last = c("c", NA, "a")
  )

  expect_identical(
    filter_segment(input, "a"),
    list(
      first = "b",
      empty = character(),
      gone = character(),
      last = c("c", NA)
    )
  )
  expect_identical(
    filter_segment(input, "a", keep_na = FALSE)$last,
    "c"
  )
  expect_identical(
    filter_segment(unname(input), "a"),
    unname(filter_segment(input, "a"))
  )
  expect_identical(filter_segment(list(), "a"), list())
})

test_that("filter_segment on a list matches filtering each document", {
  docs <- segment(
    c("今天纽约的天气真好啊", "京华大酒店的张尧经理吃了一只北京烤鸭", ""),
    worker()
  )
  per_doc <- lapply(docs, function(d) filter_segment(d, stopwords_full))

  expect_identical(filter_segment(docs, stopwords_full), per_doc)
})

test_that("filter_segment keeps names on named token vectors", {
  expect_identical(
    filter_segment(list(c(x = "a", y = "b"), c("b", "c")), "b"),
    list(c(x = "a"), "c")
  )
})

test_that("the one-pass path matches per-document filtering on edge cases", {
  latin <- c("caf\xe9", "na\xefve", "x")
  Encoding(latin) <- "latin1"
  per_doc <- function(x, words, keep_na) {
    lapply(x, function(d) {
      d <- enc2utf8(d)
      d <- d[is.na(match(d, words))]
      if (!keep_na) {
        d <- d[!is.na(d)]
      }
      d
    })
  }
  cases <- list(
    list(c("a", "b", "a"), character(), c("a", "a"), c("c", NA, "a")),
    list(first = c("a", "b"), empty = character(), last = c(NA, "a")),
    list(character(), character()),
    list(latin, c("x", "café"))
  )

  for (x in cases) {
    for (keep_na in c(TRUE, FALSE)) {
      expect_identical(
        filter_documents(x, c("a", "x"), keep_na),
        per_doc(x, c("a", "x"), keep_na)
      )
    }
  }
})
