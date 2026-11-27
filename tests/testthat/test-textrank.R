textrank_text <- paste0(
  "此外，公司拟对全资子公司吉林欧亚置业有限公司增资4.3亿元，",
  "增资后，吉林欧亚置业注册资本由7000万元增加到5亿元。",
  "吉林欧亚置业主要经营范围为房地产开发及百货零售等业务。",
  "目前在建吉林欧亚城市商业综合体项目。2013年，实现营业收入0万元，实现净利润-139.13万元。"
)

test_that("textrank returns a named vector by default", {
  ranker <- worker(type = "textrank", topn = 3)
  result <- textrank(textrank_text, ranker)

  expect_type(result, "double")
  expect_length(result, 3L)
  expect_false(is.null(names(result)))
  expect_identical(names(result), c("欧亚", "吉林", "置业"))
  expect_true(all(is.finite(unname(result))))
})

test_that("textrank supports single-character terms", {
  text <- "今天股票跌很厉害，股票又跌"
  default_result <- textrank(text, worker(type = "textrank", topn = 100))
  single_result <- textrank(
    text,
    worker(type = "textrank", topn = 100, min_keyword_length = 1)
  )

  expect_identical("跌" %in% names(default_result), FALSE)
  expect_identical("跌" %in% names(single_result), TRUE)
})

test_that("textrank can return a data frame", {
  ranker <- worker(type = "textrank", topn = 3)
  result <- textrank(textrank_text, ranker, format = "data.frame")
  result_df <- textrank_df(textrank_text, ranker)

  expect_s3_class(result, "data.frame")
  expect_identical(names(result), c("term", "weight"))
  expect_identical(result$term, c("欧亚", "吉林", "置业"))
  expect_type(result$weight, "double")
  expect_identical(result, result_df)
})

test_that("textrank can return the legacy format", {
  ranker <- worker(type = "textrank", topn = 3)
  result <- textrank(textrank_text, ranker, format = "legacy")

  expect_type(result, "character")
  expect_identical(unname(result), c("欧亚", "吉林", "置业"))
  expect_false(is.null(names(result)))
  expect_true(all(nzchar(names(result))))
})

test_that("textrank is distinct from TF-IDF keywords", {
  ranker <- worker(type = "textrank", topn = 3)
  keys_worker <- worker(type = "keywords", topn = 3)

  expect_false(identical(
    textrank(textrank_text, ranker),
    keywords(textrank_text, keys_worker)
  ))

  expect_snapshot(
    textrank(textrank_text, keys_worker),
    error = TRUE
  )

  expect_snapshot(
    keywords(textrank_text, ranker),
    error = TRUE
  )
})

test_that("textrank requires optional arguments to be named", {
  ranker <- worker(type = "textrank", topn = 3)

  expect_snapshot(
    textrank(textrank_text, ranker, "legacy"),
    error = TRUE
  )
})

test_that("textrank snapshots invalid inputs", {
  ranker <- worker(type = "textrank", topn = 3)

  expect_snapshot(
    textrank(textrank_text, ranker, format = "bad-format"),
    error = TRUE
  )

  expect_snapshot(
    textrank(5, ranker),
    error = TRUE
  )
})

test_that("textrank never returns whitespace", {
  text <- "北京烤鸭\r\n北京烤鸭\r\n好吃　好吃 好吃"

  for (symbol in c(FALSE, TRUE)) {
    worker <- worker(type = "textrank", symbol = symbol, min_keyword_length = 1)
    result <- textrank(text, worker)

    expect_setequal(names(result), c("北京烤鸭", "好吃"))
  }
})

test_that("textrank batch output matches per-document extraction", {
  ranker <- worker(type = "textrank", topn = 3)
  docs <- c(textrank_text, "北京烤鸭真好吃，北京烤鸭", "")
  singles <- lapply(docs, textrank, worker = ranker)

  expect_identical(textrank(docs, ranker), singles)
  expect_identical(textrank(docs, ranker, batch = "list"), singles)
  expect_identical(textrank_batch(docs, ranker), singles)
  expect_identical(singles[[3]], stats::setNames(numeric(), character()))

  expect_identical(
    textrank(docs, ranker, format = "data.frame"),
    lapply(docs, textrank, worker = ranker, format = "data.frame")
  )
  expect_identical(
    textrank(docs, ranker, format = "legacy"),
    lapply(docs, textrank, worker = ranker, format = "legacy")
  )
})

test_that("textrank flattens batch output", {
  ranker <- worker(type = "textrank", topn = 3)
  docs <- c(textrank_text, "北京烤鸭真好吃，北京烤鸭", "")
  singles <- lapply(docs, textrank, worker = ranker)

  expect_identical(
    textrank(docs, ranker, batch = "flatten"),
    do.call(c, singles)
  )
  expect_identical(
    textrank(docs, ranker, format = "legacy", batch = "flatten"),
    do.call(c, lapply(docs, textrank, worker = ranker, format = "legacy"))
  )

  flat <- textrank(docs, ranker, format = "data.frame", batch = "flatten")
  expect_identical(names(flat), c("doc_id", "term", "weight"))
  expect_identical(flat$doc_id, rep.int(1:3, lengths(singles)))
  expect_identical(flat$term, names(do.call(c, singles)))
  expect_identical(flat$weight, unname(do.call(c, singles)))

  expect_identical(
    textrank_batch(docs, ranker, format = "data.frame", batch = "flatten"),
    flat
  )
  expect_identical(textrank_df(docs, ranker), flat)
})

test_that("textrank keeps single-string results unchanged by batch", {
  ranker <- worker(type = "textrank", topn = 3)

  expect_identical(
    textrank(textrank_text, ranker, batch = "flatten"),
    textrank(textrank_text, ranker)
  )
  expect_identical(
    textrank_df(textrank_text, ranker),
    textrank(textrank_text, ranker, format = "data.frame")
  )
})

test_that("textrank batch applies the worker's symbol setting", {
  docs <- c("北京烤鸭，北京烤鸭！", "纽约的天气（真好）")

  for (symbol in c(FALSE, TRUE)) {
    ranker <- worker(type = "textrank", topn = 3, symbol = symbol)
    expect_identical(
      textrank(docs, ranker),
      lapply(docs, textrank, worker = ranker)
    )
  }
})

test_that("textrank batch snapshots invalid inputs", {
  ranker <- worker(type = "textrank", topn = 3)

  expect_snapshot(textrank(c("北京", NA), ranker), error = TRUE)
  expect_snapshot(textrank(character(), ranker), error = TRUE)
  expect_snapshot(
    textrank(c("北京", "纽约"), ranker, batch = "bad"),
    error = TRUE
  )
  expect_snapshot(
    textrank_batch(c("北京", "纽约"), ranker, "legacy"),
    error = TRUE
  )
})

test_that("textrank weights are normalized like Python jieba", {
  docs <- c(textrank_text, "北京烤鸭真好吃，北京烤鸭", "")
  all_candidates <- worker(type = "textrank", topn = 1e6)

  for (doc in docs[1:2]) {
    weights <- textrank(doc, all_candidates)
    # The top keyword gets exactly 1, and every weight is in (0, 1].
    expect_identical(weights[[1]], 1)
    expect_true(all(weights > 0 & weights <= 1))
    expect_false(is.unsorted(rev(weights)))

    # Normalization uses all candidates, so `topn` only truncates.
    expect_identical(
      textrank(doc, worker(type = "textrank", topn = 3)),
      utils::head(weights, 3)
    )
  }

  expect_identical(
    textrank(docs, worker(type = "textrank", topn = 3)),
    lapply(docs, function(doc) utils::head(textrank(doc, all_candidates), 3))
  )
})

test_that("textrank with topn = 0 returns no keywords", {
  expect_identical(
    textrank(textrank_text, worker(type = "textrank", topn = 0)),
    stats::setNames(numeric(), character())
  )
})
