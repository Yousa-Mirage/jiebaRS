# stop_word warns when it looks like a file path

    Code
      engine <- worker(stop_word = "stop_words.txt")
    Condition
      Warning in `worker()`:
      `stop_word` looks like a file path: "stop_words.txt".
      i `stop_word` takes the stop words themselves in jiebaRS.
      i To read stop words from a file, pass its path to `stop_word_file` instead.

---

    Code
      get_idf(list(c("a", "b")), stop_word = "my_stops.UTF8")
    Condition
      Warning in `get_idf()`:
      `stop_word` looks like a file path: "my_stops.UTF8".
      i `stop_word` takes the stop words themselves in jiebaRS.
      i To read stop words from a file, pass its path to `stop_word_file` instead.
    Output
        name count
      1    a     0
      2    b     0

