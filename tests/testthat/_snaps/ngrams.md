# count_ngrams requires optional arguments to be named

    Code
      count_ngrams(c("我", "爱", "R", "语言"), 2)
    Condition
      Error in `count_ngrams()`:
      ! `...` must be empty.
      x Problematic argument:
      * ..1 = 2
      i Did you forget to name an argument?

# count_ngrams snapshots invalid inputs

    Code
      count_ngrams(1:3)
    Condition
      Error in `count_ngrams()`:
      ! `x` must be a character vector or a list of character vectors.

---

    Code
      count_ngrams(c("a", "b"), n = c(2, 0))
    Condition
      Error in `count_ngrams()`:
      ! `n` must contain positive integers only.

---

    Code
      count_ngrams(c("a", "b"), sort = NA)
    Condition
      Error in `count_ngrams()`:
      ! `sort` must be a single `TRUE` or `FALSE` value.

# count_ngrams validates n in R

    Code
      count_ngrams(c("a", "b"), n = 1e+10)
    Condition
      Error in `count_ngrams()`:
      ! `n` must not exceed 2147483647.

---

    Code
      count_ngrams(c("a", "b"), n = -1)
    Condition
      Error in `count_ngrams()`:
      ! `n` must contain positive integers only.

---

    Code
      count_ngrams(c("a", "b"), n = c(2, NA))
    Condition
      Error in `count_ngrams()`:
      ! `n` must be a non-empty integer vector.

---

    Code
      count_ngrams(c("a", "b"), n = 1.5)
    Condition
      Error in `count_ngrams()`:
      ! `n` must be a non-empty integer vector.

---

    Code
      count_ngrams(c("a", "b"), n = integer())
    Condition
      Error in `count_ngrams()`:
      ! `n` must be a non-empty integer vector.

# count_ngrams validates sep

    Code
      count_ngrams(c("a", "b"), sep = c("-", "+"))
    Condition
      Error in `count_ngrams()`:
      ! `sep` must be a single string.

---

    Code
      count_ngrams(c("a", "b"), sep = NA)
    Condition
      Error in `count_ngrams()`:
      ! `sep` must be a single string.

