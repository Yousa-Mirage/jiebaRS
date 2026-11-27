keyword_stopword_text <- paste0(
  "今天纽约的天气真好啊，京华大酒店的张尧经理吃了一只北京烤鸭。",
  "后天纽约的天气不好，昨天纽约的天气也不好，北京烤鸭真好吃"
)

test_that("bundled stopword data can be passed to worker", {
  for (words in list(stopwords_cn, stopwords_en, stopwords_full)) {
    expect_type(words, "character")
    expect_true(length(words) > 0L)
    expect_false(anyNA(words))
    expect_true(all(nzchar(words)))
    expect_identical(anyDuplicated(words), 0L)

    cutter <- worker(stop_word = words)
    expect_identical(cutter$config$stop_word, words)
  }
})

test_that("worker stores normalized stop words in config", {
  stop_file <- withr::local_tempfile()
  writeLines(c(" 一个 ", "测试", "", "一个", "  "), stop_file, useBytes = TRUE)

  engine1 <- worker(
    stop_word = c("这是", NA_character_, "测试", "  ", "这是"),
    stop_word_file = stop_file
  )

  expect_identical(engine1$config$stop_word, c("这是", "测试", "一个"))
})

test_that("segment filters stop words from vectors and files", {
  stop_file <- withr::local_tempfile()
  writeLines(c("一个", "长江大桥"), stop_file, useBytes = TRUE)

  engine1 <- worker(
    stop_word = c("这是", "长江大桥", NA_character_, "  "),
    stop_word_file = stop_file
  )

  expect_identical(
    segment(c("南京市长江大桥", "这是一个测试"), engine1),
    list(
      "南京市",
      "测试"
    )
  )
})

test_that("tagging filters stop words from vectors and files", {
  stop_file <- withr::local_tempfile()
  writeLines(c("一个", "再"), stop_file, useBytes = TRUE)

  tagger <- worker(
    type = "tag",
    stop_word = c("这是", "来", NA_character_, "  "),
    stop_word_file = stop_file
  )

  expect_identical(
    tagging(c("这是一个测试", "再来一次"), tagger),
    list(
      stats::setNames("vn", "测试"),
      stats::setNames("m", "一次")
    )
  )
})

test_that("keywords filter stop words during TF-IDF extraction", {
  stop_file <- withr::local_tempfile()
  writeLines(c("天气"), stop_file, useBytes = TRUE)

  keys_worker <- worker(
    type = "keywords",
    topn = 5,
    stop_word = c("纽约", NA_character_, "  "),
    stop_word_file = stop_file
  )

  result <- keywords(keyword_stopword_text, keys_worker)

  expect_identical(
    names(result),
    c("北京烤鸭", "张尧", "不好", "大酒店", "京华")
  )
})

test_that("keywords do not inherit implicit default english stop words", {
  keys_worker <- worker(type = "keywords", topn = 3)

  expect_identical(
    names(keywords("this is a test", keys_worker)),
    c("is", "test", "this")
  )
})

test_that("stop words match case-insensitively for every worker type", {
  text <- "Hello world, THE Rust 语言 the end"
  stop <- c("HELLO", "the", "Rust")
  target <- c("world", "语言", "end")

  expect_identical(
    segment(text, worker(stop_word = stop)),
    target
  )
  expect_identical(
    names(tagging(text, worker(type = "tag", stop_word = stop))),
    target
  )
  expect_identical(
    segment(c(text, "The RUST"), worker(stop_word = stop), batch = "list"),
    list(target, character())
  )
  expect_false(
    any(
      c("Hello", "THE", "Rust") %in%
        names(keywords(text, worker(type = "keywords", stop_word = stop)))
    )
  )
})

test_that("stop_word warns when it looks like a file path", {
  withr::local_options(rlib_warning_verbosity = "verbose")

  expect_snapshot(engine <- worker(stop_word = "stop_words.txt"))
  # The string is still used as a single stop word, as before.
  expect_identical(engine$config$stop_word, "stop_words.txt")

  expect_snapshot(
    get_idf(list(c("a", "b")), stop_word = "my_stops.UTF8")
  )

  # An existing regular file triggers the warning even without an extension.
  stop_file <- withr::local_tempfile()
  writeLines("的", stop_file)
  expect_warning(worker(stop_word = stop_file), "looks like a file path")
})

test_that("stop_word does not warn for ordinary stop words", {
  for (words in list(
    "的",
    "/",
    "//",
    "a.b",
    "Mr.",
    stopwords_full,
    c("stop_words.txt", "other")
  )) {
    expect_no_warning(worker(stop_word = words))
  }

  # A directory is not a stop-word file.
  expect_no_warning(worker(stop_word = tempdir()))

  stop_file <- withr::local_tempfile(fileext = ".txt")
  writeLines("的", stop_file)
  expect_no_warning(worker(stop_word_file = stop_file))
})
