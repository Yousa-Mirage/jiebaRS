# textrank is distinct from TF-IDF keywords

    Code
      textrank(textrank_text, keys_worker)
    Condition
      Error in `textrank()`:
      ! `jiebar` must be a <jieba_textrank> object created with `worker(type = "textrank")`.

---

    Code
      keywords(textrank_text, ranker)
    Condition
      Error in `keywords()`:
      ! `jiebar` must be a <jieba_keywords> object created with `worker(type = "keywords")`.

# textrank requires optional arguments to be named

    Code
      textrank(textrank_text, ranker, "legacy")
    Condition
      Error in `textrank()`:
      ! `...` must be empty.
      x Problematic argument:
      * ..1 = "legacy"
      i Did you forget to name an argument?

# textrank snapshots invalid inputs

    Code
      textrank(textrank_text, ranker, format = "bad-format")
    Condition
      Error in `textrank()`:
      ! `format` must be one of "vector", "data.frame", or "legacy", not "bad-format".

---

    Code
      textrank(5, ranker)
    Condition
      Error in `textrank()`:
      ! `code` must be a non-empty character vector without missing values.

# textrank batch snapshots invalid inputs

    Code
      textrank(c("北京", NA), ranker)
    Condition
      Error in `textrank()`:
      ! `code` must be a non-empty character vector without missing values.

---

    Code
      textrank(character(), ranker)
    Condition
      Error in `textrank()`:
      ! `code` must be a non-empty character vector without missing values.

---

    Code
      textrank(c("北京", "纽约"), ranker, batch = "bad")
    Condition
      Error in `textrank()`:
      ! `batch` must be one of "list" or "flatten", not "bad".

---

    Code
      textrank_batch(c("北京", "纽约"), ranker, "legacy")
    Condition
      Error in `textrank_batch()`:
      ! `...` must be empty.
      x Problematic argument:
      * ..1 = "legacy"
      i Did you forget to name an argument?

