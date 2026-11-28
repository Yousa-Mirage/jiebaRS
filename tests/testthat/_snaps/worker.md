# dictionary files reject zero frequencies and invalid formats

    Code
      worker(user = user_zero)
    Condition
      Error in `new_worker()`:
      ! Invalid user dictionary `<user-zero>` at line 1: frequency must be greater than zero; omit it to infer it automatically.

---

    Code
      worker(dict = dict_zero)
    Condition
      Error in `new_worker()`:
      ! Invalid main dictionary `<dict-zero>` at line 1: frequency must be greater than zero.

---

    Code
      worker(user = user_bad_frequency)
    Condition
      Error in `new_worker()`:
      ! Invalid user dictionary `<user-bad-frequency>` at line 1: frequency must be a positive integer.

---

    Code
      worker(user = user_too_many)
    Condition
      Error in `new_worker()`:
      ! Invalid user dictionary `<user-too-many>` at line 1: expected `word`, `word freq`, `word tag`, or `word freq tag`.

# worker snapshots invalid dict and user inputs

    Code
      worker(dict = 5)
    Condition
      Error in `worker()`:
      ! `dict` must be `NULL` or a path to a main dictionary file.

---

    Code
      worker(dict = "/nonexistent/dict.txt")
    Condition
      Error in `worker()`:
      ! `dict` must point to an existing main dictionary file.

---

    Code
      worker(user = 5)
    Condition
      Error in `worker()`:
      ! `user` must be `NULL` or a non-empty character vector of user dictionary file paths.

---

    Code
      worker(user = "/nonexistent/user.txt")
    Condition
      Error in `worker()`:
      ! `user` must point to an existing user dictionary file.

# worker snapshots invalid type input

    Code
      worker(type = "nope")
    Condition
      Error in `worker()`:
      ! `type` must be one of "mix", "mp", "hmm", "full", "query", "tag", "keywords", or "textrank", not "nope".

# worker validates minimum keyword length

    Code
      worker(min_keyword_length = 0)
    Condition
      Error in `worker()`:
      ! `min_keyword_length` must be a positive integer.

---

    Code
      worker(min_keyword_length = 1.5)
    Condition
      Error in `worker()`:
      ! `min_keyword_length` must be a positive integer.

---

    Code
      worker(min_keyword_length = NA)
    Condition
      Error in `worker()`:
      ! `min_keyword_length` must be a positive integer.

---

    Code
      worker(min_keyword_length = NA_real_)
    Condition
      Error in `worker()`:
      ! `min_keyword_length` must be a positive integer.

---

    Code
      worker(min_keyword_length = Inf)
    Condition
      Error in `worker()`:
      ! `min_keyword_length` must be a positive integer.

---

    Code
      worker(min_keyword_length = 2^31)
    Condition
      Error in `worker()`:
      ! `min_keyword_length` must not exceed 2147483647.

# worker validates topn

    Code
      worker(topn = -1)
    Condition
      Error in `worker()`:
      ! `topn` must be a non-negative integer.

---

    Code
      worker(topn = 1.5)
    Condition
      Error in `worker()`:
      ! `topn` must be a non-negative integer.

---

    Code
      worker(topn = NA_real_)
    Condition
      Error in `worker()`:
      ! `topn` must be a non-negative integer.

---

    Code
      worker(topn = Inf)
    Condition
      Error in `worker()`:
      ! `topn` must be a non-negative integer.

---

    Code
      worker(type = "keywords", topn = 1e+10)
    Condition
      Error in `worker()`:
      ! `topn` must not exceed 2147483647.

# worker validates custom HMM model paths

    Code
      worker(hmm = "path/to/hmm_model.utf8")
    Condition
      Error in `worker()`:
      ! `hmm` must point to an existing custom HMM model file.

# worker warns once for approximate mp and hmm mappings

    `worker(type = 'mp')` is currently mapped to `jieba-rs` `cut(..., false)`` because `jieba-rs` does not expose a dedicated `mp` segmenter. Results may differ from jiebaR.
    This warning is displayed once per session.

---

    `worker(type = 'hmm')` is currently mapped to `jieba-rs` `cut(..., true)`` because `jieba-rs` does not expose a dedicated `hmm` segmenter. Results may differ from jiebaR.
    This warning is displayed once per session.

# worker rejects the removed bylines argument

    Code
      worker(bylines = TRUE)
    Condition
      Error in `worker()`:
      ! `...` must be empty.
      x Problematic argument:
      * bylines = TRUE

# workers restored from serialization fail with a clear error

    Code
      segment("测试", seg)
    Condition
      Error in `segment()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      segment(c("测试", "文本"), seg)
    Condition
      Error in `segment()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      tagging("测试", tagger)
    Condition
      Error in `tagging()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      keywords("测试文本", keys)
    Condition
      Error in `keywords()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      textrank("测试文本", ranker)
    Condition
      Error in `textrank()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      new_user_word(seg, "测试词")
    Condition
      Error in `new_user_word()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      import_cidian(seg, fake_cidian)
    Condition
      Error in `import_cidian()`:
      ! `worker` is no longer a usable worker.
      x Its native handle is invalid, which happens after the worker is restored by `readRDS()`, `load()`, or a saved workspace.
      i Workers cannot be serialized; create a new one with `worker()`.

---

    Code
      print(seg)
    Output
      <jieba_worker>
        type: mix
        status: invalid (restored from a saved object; create a new worker)
        hmm: TRUE
        symbol: FALSE

---

    Code
      print(worker())
    Output
      <jieba_worker>
        type: mix
        hmm: TRUE
        symbol: FALSE

# workers cannot be modified by assignment

    Code
      w$ptr <- NULL
    Condition
      Error in `$<-`:
      ! A <jieba_worker> object can't be modified.
      i Build a new worker with `worker()` instead.
      i To add words to its dictionary, use `new_user_word()`.
    Code
      w["x"] <- "y"
    Condition
      Error in `[<-`:
      ! A <jieba_worker> object can't be modified.
      i Build a new worker with `worker()` instead.
      i To add words to its dictionary, use `new_user_word()`.
    Code
      w[["type"]] <- "tag"
    Condition
      Error in `[[<-`:
      ! A <jieba_worker> object can't be modified.
      i Build a new worker with `worker()` instead.
      i To add words to its dictionary, use `new_user_word()`.

