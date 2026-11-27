# get_idf refuses to write words containing whitespace

    Code
      get_idf(docs, path = out_file)
    Condition
      Error in `get_idf()`:
      ! Cannot write words containing whitespace to an IDF file.
      x Found 3 such words: " ", "a b", and "x　y".
      i Remove them from `x` first, for example with `filter_segment()`.

# get_idf snapshots invalid inputs

    Code
      get_idf("not a list")
    Condition
      Error in `get_idf()`:
      ! `x` must be a list of character vectors.

---

    Code
      get_idf(list())
    Condition
      Error in `get_idf()`:
      ! `x` must contain at least one document.

---

    Code
      get_idf(list(c("a"), 5))
    Condition
      Error in `get_idf()`:
      ! Every element of `x` must be a character vector.

---

    Code
      get_idf(idf_docs, path = 5)
    Condition
      Error in `get_idf()`:
      ! `path` must be `"NULL"` or a single file path string.

