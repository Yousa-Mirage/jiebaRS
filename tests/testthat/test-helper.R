test_that("normalize_stop_words merges and normalizes vectors and files", {
  stop_file <- withr::local_tempfile()
  writeLines(c(" 一个 ", "测试", "", "一个", "  "), stop_file, useBytes = TRUE)

  expect_identical(
    normalize_stop_words(
      stop_word = c("这是", NA_character_, "测试", "  ", "这是"),
      stop_word_file = stop_file
    ),
    c("这是", "测试", "一个")
  )
})

test_that("normalize_stop_words validates inputs", {
  expect_snapshot(
    normalize_stop_words(stop_word = 1:3),
    error = TRUE
  )

  expect_snapshot(
    normalize_stop_words(stop_word_file = 1),
    error = TRUE
  )

  expect_snapshot(
    normalize_stop_words(stop_word_file = tempfile()),
    error = TRUE
  )
})

test_that("symbol handling is reused by segment", {
  keep_symbols <- worker(symbol = TRUE)
  drop_symbols <- worker(symbol = FALSE)

  expect_identical(
    segment("你好，世界！", keep_symbols),
    c("你好", "，", "世界", "！")
  )
  expect_identical(
    segment("你好，世界！", drop_symbols),
    c("你好", "世界")
  )
})

test_that("symbol = FALSE keeps Unicode letters, marks, and numbers", {
  # "e" + combining acute (Mn), Greek letter + digit, enclosed letter (So,
  # dropped) followed by numbers of category No and Nl (kept).
  expect_identical(
    segment(
      c("cafe\u0301!", "\u03b22\uff1f", "\u24d0\u2460\u216b\u00bd"),
      worker(),
      batch = "list"
    ),
    list(c("cafe", "\u0301"), c("\u03b2", "2"), c("\u2460", "\u216b", "\u00bd"))
  )
})

test_that("symbol handling applies to tagging and batch input", {
  expect_identical(
    tagging("你好，世界！", worker(type = "tag")),
    c(你好 = "l", 世界 = "n")
  )
  expect_identical(
    names(tagging("你好，世界！", worker(type = "tag", symbol = TRUE))),
    c("你好", "，", "世界", "！")
  )
  expect_identical(
    segment(c("你好，世界！", "R 语言。"), worker(), batch = "list"),
    list(c("你好", "世界"), c("R", "语言"))
  )
  expect_identical(
    segment(
      c("你好，世界！", "R 语言。"),
      worker(symbol = TRUE),
      batch = "list"
    ),
    list(c("你好", "，", "世界", "！"), c("R", "语言", "。"))
  )
})
