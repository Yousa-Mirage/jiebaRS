# deprecated argument names produce lifecycle warnings

    Code
      segment(code = "南京市长江大桥", jiebar = seg)
    Condition
      Warning:
      The `code` argument of `segment()` is deprecated as of jiebaRS 0.4.0.
      i Please use the `x` argument instead.
      Warning:
      The `jiebar` argument of `segment()` is deprecated as of jiebaRS 0.4.0.
      i Please use the `worker` argument instead.
    Output
      [1] "南京市"   "长江大桥"

---

    Code
      filter_segment(input = c("a", "b"), "a")
    Condition
      Warning:
      The `input` argument of `filter_segment()` is deprecated as of jiebaRS 0.4.0.
      i Please use the `x` argument instead.
    Output
      [1] "b"

# supplying a new name and its deprecated alias together errors

    Code
      segment("南京", seg, code = "北京")
    Condition
      Error in `segment()`:
      ! Can't supply both `x` and its deprecated alias `code`.
      i Use only `x`.

---

    Code
      segment("南京", seg, jiebar = seg)
    Condition
      Error in `segment()`:
      ! Can't supply both `worker` and its deprecated alias `jiebar`.
      i Use only `worker`.

---

    Code
      segment()
    Condition
      Error in `segment()`:
      ! `x` is absent but must be supplied.

---

    Code
      segment("南京")
    Condition
      Error in `segment()`:
      ! `worker` is absent but must be supplied.

