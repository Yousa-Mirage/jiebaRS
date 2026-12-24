# jiebaRS (development version)

## 更新记录

### 修复

- `worker(type = "full")` 现在会保留词典中没有的汉字（如“燹”），此前会将其丢弃。

### 性能

- 更新至 `jieba-rs` 0.12.1 和 `cidian-rs` 0.2.0。以整本《红楼梦》为例，`keywords()`
  快约 2.4 倍，`textrank()` 快约 1.4 倍，分词和词性标注快约 10%–20%。

## Changelog

### Bug fixes

- `worker(type = "full")` now keeps Chinese characters that are not in the
  dictionary (such as "燹") instead of dropping them.

### Performance

- Updated to `jieba-rs` 0.12.1 and `cidian-rs` 0.2.0. On all of *Dream of the Red
  Chamber*, `keywords()` is about 2.4x faster, `textrank()` about 1.4x faster,
  and segmentation and tagging about 10-20% faster.

# jiebaRS 0.4.1

## 更新记录

### 修复

- 通过 `$<-`、`[<-` 或 `[[<-` 修改 worker 对象现在会报错。

## Changelog

### Bug fixes

- Assigning into a worker with `$<-`, `[<-`, or `[[<-` will throw an error. 

# jiebaRS 0.4.0

## 更新记录

### 破坏性变更

- `textrank()` 的权重现在与 Python jieba 一样做归一化：最高的关键词权重为 1，
  所有权重都在 (0, 1] 之间。不改变关键词及其顺序。
- 移除了 `worker()` 中已弃用的 `bylines` 参数和 `segment()` 中已弃用的 `mod`
  参数。此前传入它们会被忽略，现在则会报错。

### 弃用

- 统一了参数名：`segment()`、`tagging()`、`keywords()`、`textrank()` 及其
  `_batch()` 和 `_df()` 版本的第一个参数统一为 `x`，worker 参数统一为 `worker`；
  `filter_segment()` 的 `input` 也改为 `x`。
- 旧参数名 `code`、`texts`、`input` 和 `jiebar` 仍然可用，但会给出弃用警告，
  将在未来版本中移除。按位置调用（如 `segment(text, seg)`）不受影响。

### 新增

- `keywords()` 和 `textrank()` 现在支持多个字符串的并行批量提取，每个字符串作为
  一篇文档；新增 `keywords_batch()` 和 `textrank_batch()`。批量提取比逐个调用快
  约 7 倍。
- `worker()` 和 `get_idf()` 在 `stop_word` 看起来像文件路径时会发出警告（例如以
  `.txt` 结尾或指向一个已有文件）。jiebaR 中 `stop_word` 接收文件路径，而 jiebaRS
  中它接收停用词本身，文件路径应传给 `stop_word_file`。

### 修复

- 修复了含大写字母的停用词（如 `"Hello"`）在 `segment()` 和 `tagging()` 中不生
  效的问题。现在所有 worker 类型都以不区分大小写的方式匹配停用词。
- 修复了 `symbol = TRUE` 时 `segment()` 和 `tagging()` 会返回换行符、制表符、
  全角空格等空白 token 的问题。
- 修复了 `keywords()` 和 `textrank()` 在 `min_keyword_length = 1` 时会把空格、
  换行等空白字符当作关键词返回的问题；空白也不再计入 TF-IDF 的词频总数。
- `worker()` 的 `topn`、`min_keyword_length` 以及 `new_user_word()` 的 `freq`
  现在会拒绝超出 R 整数范围的值、`Inf` 和 `NA_real_`，而非被静默转换为 `NA`。
- `count_ngrams()` 现在会跳过包含 `NA` token 的 n-gram，不再生成 `"a NA"`。
- `get_idf(path = ...)` 遇到含空白字符的词时会报错，避免写出无法被
  `worker(idf = ...)` 读取的 IDF 文件。
- `tagging()` 对单个字符串输入也会校验 `batch` 参数，与 `segment()` 保持一致。
- 通过 `saveRDS()`/`readRDS()`、`save()`/`load()` 或保存的工作空间恢复的 worker
  现在会给出清晰的错误信息，提示重新创建 worker；`print()` 也会标注其已失效。

### 性能

全面提升了性能，所有结果与之前完全相同。

- `get_idf()` 在文档数量较多时显著提速（2 万篇文档从约 19 秒降至 0.1 秒以内）。
- `symbol = FALSE` 时的符号预处理改为在 Rust 中并行完成；批量分词提速约 2 倍。
- 长文本的分词和词性标注会在不影响结果的位置自动拆分并行处理，整本《红楼梦》
  分词和标注均快约 2.3 倍。
- 使用内置词典的 worker 共享同一份词典，仅在被修改时复制：新建 `worker()` 从约
  20 毫秒降至 0.03 毫秒，多个 `worker()` 时内存占用显著减少。
- `count_ngrams()` 改为在 Rust 中计数和排序，快约 2–4 倍；`filter_segment()`
  在文档较多、停用词表较大时最高快约 9 倍。
- 按文档返回数据框的 `tagging()` 和 `keywords()` 快约 3–6 倍；`keywords()` 和
  `textrank()` 的结果直接在 Rust 中生成。

## Changelog

### Breaking changes

- `textrank()` weights are now normalized like Python jieba: the top keyword
  has weight 1 and all weights are in (0, 1]. Keywords and their order are
  unchanged.
- The deprecated `bylines` argument of `worker()` and `mod` argument of
  `segment()` has been removed. Previously, passing these in would result in
  them being ignored; now, it will trigger an error.

### Deprecations

- Argument names are now consistent: the first argument of `segment()`,
  `tagging()`, `keywords()`, `textrank()`, and their `_batch()` and `_df()`
  variants is `x`, and the worker argument is `worker`; `filter_segment()`'s
  `input` is now `x` as well.
- The old names `code`, `texts`, `input`, and `jiebar` still work but give a
  deprecation warning, and will be removed in a future release. Positional calls
  such as `segment(text, seg)` are unaffected.

### New features

- `keywords()` and `textrank()` now accept multiple strings, extracting keywords
  from each document in parallel, and the new `keywords_batch()` and
  `textrank_batch()` wrappers are available. Batch extraction is about 7x faster
  than calling the single-string version in a loop.
- `worker()` and `get_idf()` now warn when `stop_word` looks like a file path,
  for example when it ends in `.txt` or names an existing file. In jiebaR,
  `stop_word` took a file path; in jiebaRS it takes the stop words themselves,
  and a file path belongs in `stop_word_file`.

### Bug fixes

- Stop words containing uppercase letters (such as `"Hello"`) now take effect in
  `segment()` and `tagging()`. Stop words are now matched case-insensitively by
  every worker type.
- `segment()` and `tagging()` no longer return whitespace tokens such as line
  breaks, tabs, and ideographic spaces when the worker uses `symbol = TRUE`.
- `keywords()` and `textrank()` no longer return whitespace such as spaces or line
  breaks as keywords when `min_keyword_length = 1`, and whitespace no longer
  counts toward TF-IDF term totals.
- `worker()` now rejects `topn` and `min_keyword_length` values that are
  `NA_real_`, infinite, or exceed the R integer range, and `new_user_word()`
  rejects `freq` values above the integer range, instead of silently coercing
  them to `NA`.
- `count_ngrams()` now skips n-grams that contain `NA` tokens instead of
  producing terms such as `"a NA"`.
- `get_idf(path = ...)` now errors on words containing whitespace instead of
  writing an IDF file that `worker(idf = ...)` cannot read.
- `tagging()` now validates `batch` for single-string input as well, matching
  `segment()`.
- Workers restored by `saveRDS()`/`readRDS()`, `save()`/`load()`, or a saved
  workspace now fail with a clear error asking you to create a new worker, and
  `print()` marks them as invalid.

### Performance

Performance is improved throughout, with identical results.

- `get_idf()` is much faster on many documents (20,000 documents went from
  about 19 seconds to under 0.1 seconds).
- Symbol preprocessing for `symbol = FALSE` now runs in parallel in Rust
  instead of R's `gsub()`; batch segmentation is about 2x faster.
- Long texts are split where the result cannot change and segmented or
  tagged in parallel; segmenting or tagging all of *Dream of the Red Chamber*
  is about 2.3x faster.
- Workers using the embedded dictionary share one copy of it, copied only
  when a worker is modified: `worker()` takes about 0.03 ms instead of 20 ms,
  and each worker no longer uses about 14 MB of extra memory.
- `count_ngrams()` counts and sorts in Rust and is about 2-4x faster;
  `filter_segment()` is up to about 9x faster with many documents and large
  stopword lists.
- `tagging()` and `keywords()` returning one data frame per document are
  about 3-6x faster, and `keywords()` and `textrank()` results are built
  directly in Rust.

# jiebaRS 0.3.1

## 更新记录

- 更新至 jieba-rs 0.11
- 优化了 README

## Changelog

- Updated to jieba-rs 0.11
- Optimized README

# jiebaRS 0.3.0

## 更新记录

- 通过选择匹配的 Rust 目标，修复了在原生 Windows ARM64 平台上的源代码安装问题。
- 添加了 `import_cidian()` 函数，用于将 SCEL、QCEL、QPYD、BDICT 和 BCD 输入法字
  典中的单词导入到现有 worker 中。
- 添加了 `read_cidian()` 函数，用于将支持的输入法词典读取到包含条目和编码组件
  数据框中。
- 提供了 `stopwords_cn`、`stopwords_en` 和 `stopwords_full` 三份停用词表。停用
  词过滤默认情况下仍处于禁用状态。
- 移除了 `get_tuple()` 函数；请使用 `count_ngrams()` 函数进行 n-gram 计数。
- 函数现在拒绝未命名的可选参数；请按名称提供可选参数。
- 不再生成内部原生桥接函数的文档。

## Changelog

- Fixed source installation on native Windows ARM64 by selecting the matching
  Rust target.
- Added `import_cidian()` to import words from SCEL, QCEL, QPYD, BDICT, and BCD
  input-method dictionaries into an existing worker.
- Added `read_cidian()` to read supported input-method dictionaries into a data
  frame of entries and coding components.
- Bundled `stopwords_cn`, `stopwords_en`, and `stopwords_full` stopwords
  datasets are now available for explicit use; stopword filtering remains
  disabled by default.
- Removed `get_tuple()`; use `count_ngrams()` for n-gram counting.
- Exported functions now reject unnamed optional arguments; supply optional
  arguments by name.
- Documentation for internal native bridge functions is no longer generated for
  users.

# jiebaRS 0.2.0

## 更新记录

- 自定义词典和模型文件通过一个通用的 UTF-8 层读取，该层可以处理前导 BOM 并报
  告无效格式。
- 拒绝自定义 IDF 词典中的重复条目。
- 用户词典中省略词频的条目现在会自动推断为 1，词频为 0 的条目会被拒绝。
- 支持来自 `jiebaR` 的旧版 `word tag` 条目。
- `worker()` 现在接受 `min_keyword_length` 参数，用于控制 TF-IDF 和 TextRank
  关键词提取返回的词项的最小 Unicode 长度。
- `worker()` 现在接受通过 `user` 参数传入的一个或多个用户词典路径；词典会按照
  提供的顺序附加到路径中
  [qinwf/jiebaR#69](https://github.com/qinwf/jiebaR/issues/69)）。

## Changelog

- Custom dictionary and model files are now read through a common UTF-8 layer
  that handles a leading BOM and reports invalid formats.
- Reject duplicate entries in custom IDF dictionaries now.
- User dictionary entries with an omitted frequency now infer one
  automatically, zero frequencies are rejected.
- Legacy `word tag` entries from `jiebaR` are supported.
- `worker()` now accepts `min_keyword_length` to control the minimum Unicode
  length of terms returned by TF-IDF and TextRank keyword extraction.
- `worker()` now accepts one or more user dictionary paths through `user`;
  dictionaries are appended in the supplied order
  ([qinwf/jiebaR#69](https://github.com/qinwf/jiebaR/issues/69)).

# jiebaRS 0.1.0

## 更新记录

初始 CRAN 提交。已实现以下 API：

- Worker：
  - `worker`
- 分词：
  - `segment`
  - `segment_batch`
- 词性：
  - `tagging`
  - `tagging_batch`
- 关键词提取：
  - `keywords`
  - `keywords_df`
  - `textrank`
  - `textrank_df`
- 词频和 N 元语法：
  - `freq`
  - `count_ngrams`
  - `get_tuple`
- 工具函数：
  - `filter_segment`
  - `new_user_word`
  - `add_word`
  - `get_idf`

添加了必要的测试、文档、基准测试和网站。

## Changelog

Initial CRAN submission. Implemented these APIs:

- Workers:
  - `worker`
- Segmentation:
  - `segment`
  - `segment_batch`
- Speech Tagging:
  - `tagging`
  - `tagging_batch`
- Keyword Extraction:
  - `keywords`
  - `keywords_df`
  - `textrank`
  - `textrank_df`
- Word Frequency and N-grams:
  - `freq`
  - `count_ngrams`
  - `get_tuple`
- Utilities:
  - `filter_segment`
  - `new_user_word`
  - `add_word`
  - `get_idf`

Added necessary tests, documents, a benchmark, and the website.
