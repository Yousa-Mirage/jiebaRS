
<!-- README.md is generated from README.Rmd. Please edit that file -->

# jiebaRS

<div align="center">

<!-- badges: start -->

[![GitHub
Stars](https://img.shields.io/github/stars/Yousa-Mirage/jiebaRS?style=social)](https://github.com/Yousa-Mirage/jiebaRS)
[![CRAN
status](https://www.r-pkg.org/badges/version/jiebaRS)](https://CRAN.R-project.org/package=jiebaRS)
[![R-universe
version](https://Yousa-Mirage.r-universe.dev/jiebaRS/badges/version)](https://Yousa-Mirage.r-universe.dev/jiebaRS)
[![License:
MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

<!-- badges: end -->

[简体中文](https://yousa-mirage.github.io/jiebaRS/index.html) \|
[English](https://yousa-mirage.github.io/jiebaRS/README_en.html)

</div>

**jiebaRS** is a Rust-backed replacement of
[jiebaR](https://github.com/qinwf/jiebaR) for Chinese text segmentation,
part-of-speech tagging, and keyword extraction. It uses
[jieba-rs](https://github.com/messense/jieba-rs) as the segmentation
engine, bringing modern performance and maintainability.

[qinwf](https://github.com/qinwf) created jiebaR based on cppjieba many
years ago, which has long been the go-to tool for Chinese text
segmentation in R. However, qinwf has stopped maintaining jiebaR, and
jiebaR has been removed from
[CRAN](https://CRAN.R-project.org/package=jiebaR), making it unavailable
for direct installation. This has caused inconvenience and confusion in
R teaching and research. Therefore, based on the well-featured,
performant, and actively maintained Rust jieba-rs crate, I developed
**jiebaRS** to provide R users with a modern and easy-to-use Chinese
text segmentation tool, maintaining much compatibility with the original
jiebaR API.

## Installation

### From CRAN

You can install the released version of jiebaRS from CRAN:

``` r
install.packages("jiebaRS")
```

> If you are on Linux, you can try to install pre-compiled binaries
> [from
> P3M](https://packagemanager.posit.co/client/#/repos/cran/packages/jiebaRS/overview)
> for different Linux distributions, so don’t need to compile from
> source.

### From R-universe / R-multiverse

A prebuilt binary is hosted on R-universe and R-multiverse:

``` r
# From R-universe
install.packages("jiebaRS", repos = "https://yousa-mirage.r-universe.dev")

# From R-multiverse
install.packages("jiebaRS", repos = "https://community.r-multiverse.org")
```

### From Source Code

Install from source with [pak](https://pak.r-lib.org/):

``` r
pak::pak("Yousa-Mirage/jiebaRS")
```

> **Note:** Building from source requires Rust tool chain to compile the
> Rust backend.

## Usage

``` r
library(jiebaRS)
```

### Segmentation

Create a worker and segment a text:

``` r
cutter <- worker()
segment("南京市长江大桥", cutter)
#> [1] "南京市"   "长江大桥"
```

Batch segmentation supports multiple strings with `batch` aggregation.
It will automatically segment parallelly if more than one strings are
provided, making it much faster than jiebaR.

``` r
texts <- c("南京市长江大桥。", "这是一个测试，小明很聪明。")

# list: one character vector per input string
segment_batch(texts, cutter, batch = "list")
#> [[1]]
#> [1] "南京市"   "长江大桥"
#> 
#> [[2]]
#> [1] "这是" "一个" "测试" "小明" "很"   "聪明"

# flatten: all tokens concatenated into one vector
segment_batch(texts, cutter, batch = "flatten")
#> [1] "南京市"   "长江大桥" "这是"     "一个"     "测试"     "小明"     "很"      
#> [8] "聪明"

# data.frame: doc_id + word columns
segment_batch(texts, cutter, batch = "data.frame")
#>   doc_id     word
#> 1      1   南京市
#> 2      1 长江大桥
#> 3      2     这是
#> 4      2     一个
#> 5      2     测试
#> 6      2     小明
#> 7      2       很
#> 8      2     聪明
```

If you want to segment a very long text parallelly, you can split it
into 32~128 chunks and then use `segment_batch()`.

### Speech Tagging

You can tag segmented words with part-of-speech (POS) tags using the
`tagging()` function:

``` r
tagger <- worker(type = "tag")

# Default: named vector (terms as names, tags as values)
tagging("这是一个测试，小明很聪明。", tagger)
#> 这是 一个 测试 小明   很 聪明 
#>  "v"  "m" "vn" "nr" "zg"  "a"

# data.frame: term + tag columns
tagging("这是一个测试，小明很聪明。", tagger, format = "data.frame")
#>   term tag
#> 1 这是   v
#> 2 一个   m
#> 3 测试  vn
#> 4 小明  nr
#> 5   很  zg
#> 6 聪明   a

# legacy: jiebaR-style (terms as values, tags as names)
tagging("这是一个测试，小明很聪明。", tagger, format = "legacy")
#>      v      m     vn     nr     zg      a 
#> "这是" "一个" "测试" "小明"   "很" "聪明"
```

### Keyword Extraction

You can extract keywords using TF-IDF with the `keywords()` function:

``` r
keys <- worker(type = "keywords", topn = 3)

text <- "今天纽约的天气真好啊，京华大酒店的张尧经理吃了一只北京烤鸭。后天纽约的天气不好，昨天纽约的天气也不好，北京烤鸭真好吃。"

# Named numeric vector (keyword -> weight)
keywords(text, keys)
#>  北京烤鸭      纽约      天气 
#> 1.2514383 1.0095837 0.9689916

# Data frame with term + weight columns
keywords_df(text, keys)
#>       term    weight
#> 1 北京烤鸭 1.2514383
#> 2     纽约 1.0095837
#> 3     天气 0.9689916
```

You can also use the TextRank algorithm with the `textrank()` function.
This is available in [Python’s jieba](https://github.com/fxsjy/jieba)
but not in the old jiebaR.

``` r
ranker <- worker(type = "textrank", topn = 3)

textrank(text, ranker)
#>      天气      纽约      不好 
#> 1.0000000 0.9932553 0.7067973

textrank_df(text, ranker)
#>   term    weight
#> 1 天气 1.0000000
#> 2 纽约 0.9932553
#> 3 不好 0.7067973
```

Batch extraction also accepts multiple strings: each string is treated
as one document, documents are processed in parallel, and up to `topn`
keywords are returned per document. With many documents, this is about
7x faster than calling `keywords()` on each one.

``` r
docs <- c(
  "今天纽约的天气真好啊，京华大酒店的张尧经理吃了一只北京烤鸭。",
  "后天纽约的天气不好，昨天纽约的天气也不好，北京烤鸭真好吃。"
)

# list: one result per document
keywords_batch(docs, keys)
#> [[1]]
#>  北京烤鸭      张尧    大酒店 
#> 1.2514383 1.1954768 0.9569944 
#> 
#> [[2]]
#>     纽约     天气 北京烤鸭 
#> 1.346112 1.291989 1.251438

# flatten + data.frame: doc_id + term + weight columns
keywords_batch(docs, keys, format = "data.frame", batch = "flatten")
#>   doc_id     term    weight
#> 1      1 北京烤鸭 1.2514383
#> 2      1     张尧 1.1954768
#> 3      1   大酒店 0.9569944
#> 4      2     纽约 1.3461116
#> 5      2     天气 1.2919888
#> 6      2 北京烤鸭 1.2514383

# textrank_batch() works the same way; keywords_df() / textrank_df() also add doc_id for multiple documents
textrank_df(docs, ranker)
#>   doc_id term    weight
#> 1      1 经理 1.0000000
#> 2      1 真好 0.9672115
#> 3      1 京华 0.9533896
#> 4      2 不好 1.0000000
#> 5      2 天气 0.9730441
#> 6      2 纽约 0.8520106
```

### Custom Dictionaries

Load a custom **main dictionary** (`dict` replaces the embedded
dictionary) or a **user dictionary** (`user` appends to the main
dictionary). Both files use the line format: `word [freq] [tag]`.

``` r
# User dictionary: add new words to the default dictionary
user_file <- withr::local_tempfile()
writeLines(c("量子机器狗 1000 n", "超导量子比特 1000"), user_file, useBytes = TRUE)

cutter2 <- worker(user = user_file)
segment("量子机器狗和超导量子比特", cutter2)
#> [1] "量子机器狗"   "和"           "超导量子比特"
```

Add words dynamically with `new_user_word()` (alias: `add_word()`):

``` r
cutter3 <- worker()
segment("量子机器狗和超导量子比特", cutter3)
#> [1] "量子" "机器" "狗"   "和"   "超导" "量子" "比特"

new_user_word(cutter3, "量子机器狗", tags = "n")
add_word(cutter3, "超导量子比特", tags = "n")  # alias
segment("量子机器狗和超导量子比特", cutter3)
#> [1] "量子机器狗"   "和"           "超导量子比特"
```

Input-method dictionaries can also be imported directly. The supported
formats are `.scel`, `.qcel`, `.qpyd`, `.bdict`, and `.bcd`; the parser
is selected automatically from the file extension. Words are added to
the existing worker. The source dictionary’s codes and weights are
ignored by default, and imported words receive no tag unless one is
supplied.

``` r
cutter_cidian <- worker()
import_cidian(cutter_cidian, "dictionary.scel")
segment("词库中的词语", cutter_cidian)

# Assign one tag to all imported words
import_cidian(cutter_cidian, "dictionary.qcel", tag = "n")

# Read dictionary entries and their codes directly
dictionary <- read_cidian("dictionary.scel")
head(dictionary)
```

### Stop Words

Supply stop words as a character vector via the `stop_word` parameter or
a file path via the `stop_word_file` parameter. Stop words are filtered
from segmentation and keyword extraction results.

jiebaRS bundles three stopword lists from
[Northriven/Stopwords](https://github.com/Northriven/Stopwords). Pass
one to `stop_word` when needed:

- `stopwords_cn`: a comprehensive Chinese stopword list
- `stopwords_en`: a commonly used English stopword list
- `stopwords_full`: a comprehensive Chinese and English stopword list

``` r
cutter4 <- worker(stop_word = stopwords_cn)
segment("这是一个关于中文分词的测试", cutter4)
#> [1] "这是" "中文" "分词" "测试"
```

### Custom IDF + `get_idf()`

Compute an IDF dictionary from your own corpus of segmented documents,
then use it for TF-IDF keyword extraction:

``` r
docs <- list(
  c("北京", "烤鸭", "纽约"),
  c("北京", "天气"),
  c("纽约", "天气")
)

idf_file <- withr::local_tempfile()
get_idf(docs, path = idf_file)

keys_custom <- worker(type = "keywords", topn = 3, idf = idf_file)
keywords(text, keys_custom)
#>       天气       纽约       不好 
#> 0.06081977 0.06081977 0.04054651
```

### Word Frequency & N-grams

Two small but useful functions are provided for word frequency and
n-gram counts:

``` r
tokens <- segment("南京市长江大桥南京市", worker())

# Word frequency
freq(tokens)
#>       char freq
#> 1   南京市    2
#> 2 长江大桥    1

# Sorted by descending frequency
freq(tokens, sort = TRUE)
#>       char freq
#> 1   南京市    2
#> 2 长江大桥    1

# N-gram counts (default: bigrams)
count_ngrams(tokens, n = 2)
#>              term n count
#> 1 南京市 长江大桥 2     1
#> 2 长江大桥 南京市 2     1

# Multiple n sizes, as a named vector
count_ngrams(tokens, n = 1:2, format = "vector")
#>          南京市        长江大桥 南京市 长江大桥 长江大桥 南京市 
#>               2               1               1               1
```

## Compare with jiebaR

jiebaRS and jiebaR are both based on the jieba segmentation algorithm,
but there are inevitably subtle differences between the Rust backend
(jieba-rs) and the C++ backend (cppjieba). The results below are
measured on the full text of *Fortress Besieged* (围城) and *Dream of
the Red Chamber* (红楼梦).

### Segmentation Similarity

Both packages use default settings. Whitespace-only tokens are excluded.
The token difference is how many more tokens jiebaRS returns than
jiebaR.

| Corpus | Characters | jiebaRS tokens | jiebaR tokens | Token difference | jiebaRS vocab | jiebaR vocab | Vocab Jaccard | Boundary F1 |
|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| Fortress Besieged | 246,625 | 128,985 | 128,849 | 0.11% | 18,375 | 18,793 | 0.929 | 0.968 |
| Dream of the Red Chamber | 855,342 | 451,792 | 451,109 | 0.15% | 44,634 | 45,595 | 0.865 | 0.941 |

Without whitespace tokens, the total token counts differ by 0.11%–0.15%,
and the vocabularies have a Jaccard similarity of 0.865–0.929. To
compare where tokens are split, the script also segments with
`symbol = TRUE`, where both packages keep exactly the same characters. A
token counts as identical when it starts and ends at the same positions;
with jiebaR as the reference, the F1 score is 0.941–0.968.

The differences come mainly from their recognition of out-of-vocabulary
words (HMM). With HMM disabled, the consistency rate can reach over
99.5%. For example, in *Fortress Besieged* jiebaRS almost always keeps
the protagonist’s name `"鸿渐"` as one word (1,277 times), while jiebaR
does so only 703 times and otherwise splits it into `"鸿"` + `"渐"`. In
*Dream of the Red Chamber*, jiebaR treats `"笑道"` (“said with a smile”)
as one word (1,399 times), while jiebaRS splits it into `"笑"` + `"道"`.

### Speed

These are measured times (medians) for jiebaRS and jiebaR on the full
texts of *Fortress Besieged* and *Dream of the Red Chamber*. Every input
mode covers the same text: the whole novel as one string, split into
paragraphs, or split into sentences. jiebaR has no batch API, so it is
called once per string; jiebaRS is timed both that way and as one batch
call. Time units are in milliseconds and speedups are relative to
jiebaR.

| Corpus | Task | Input | jiebaR | jiebaRS per string | jiebaRS batch | Per-string speedup | Batch speedup |
|:---|:---|:---|---:|---:|---:|---:|---:|
| Fortress Besieged | Segmentation | Whole text (1) | 43.0 | 3.8 | 3.9 | 11.3x | 11.1x |
| Fortress Besieged | Segmentation | Paragraphs (245) | 49.1 | 9.7 | 4.2 | 5.0x | 11.8x |
| Fortress Besieged | Segmentation | Sentences (8,849) | 154.3 | 54.2 | 6.1 | 2.9x | 25.1x |
| Fortress Besieged | POS tagging | Whole text (1) | 59.2 | 6.9 | 7.0 | 8.6x | 8.4x |
| Fortress Besieged | POS tagging | Paragraphs (245) | 61.2 | 17.7 | 6.9 | 3.5x | 8.9x |
| Fortress Besieged | POS tagging | Sentences (8,849) | 155.6 | 220.2 | 29.3 | 0.7x | 5.3x |
| Fortress Besieged | Keywords | Whole text (1) | 54.7 | 13.1 | 13.2 | 4.2x | 4.1x |
| Fortress Besieged | Keywords | Paragraphs (245) | 61.1 | 31.1 | 5.6 | 2.0x | 10.8x |
| Dream of the Red Chamber | Segmentation | Whole text (1) | 154.2 | 19.2 | 19.8 | 8.0x | 7.8x |
| Dream of the Red Chamber | Segmentation | Paragraphs (2,654) | 216.2 | 60.1 | 19.5 | 3.6x | 11.1x |
| Dream of the Red Chamber | Segmentation | Sentences (16,095) | 391.2 | 135.2 | 23.7 | 2.9x | 16.5x |
| Dream of the Red Chamber | POS tagging | Whole text (1) | 196.4 | 31.9 | 31.8 | 6.2x | 6.2x |
| Dream of the Red Chamber | POS tagging | Paragraphs (2,654) | 237.0 | 131.6 | 35.6 | 1.8x | 6.7x |
| Dream of the Red Chamber | POS tagging | Sentences (16,095) | 419.3 | 471.9 | 74.6 | 0.9x | 5.6x |
| Dream of the Red Chamber | Keywords | Whole text (1) | 177.9 | 50.9 | 50.8 | 3.5x | 3.5x |
| Dream of the Red Chamber | Keywords | Paragraphs (2,654) | 250.2 | 312.7 | 17.8 | 0.8x | 14.1x |

On a single long text, jiebaRS automatically splits it where the result
cannot change and processes the pieces in parallel: segmentation is
7.8–11.1x and tagging 6.2–8.4x faster than jiebaR. Keyword extraction
needs the whole text and is not split; it is 3.5–4.1x faster. On many
strings, a batch call runs in parallel and is 5.3–25.1x faster. Called
once per string, segmentation is still 2.9–5.0x faster, but tagging and
keyword extraction have a higher fixed cost per call and can be slower
than jiebaR on many very short inputs (down to 0.7x). When processing
many strings, pass the whole character vector in one call.

Test environment: Apple M5, macOS Golden Gate 27.2.1, R version 4.6.2
(2026-10-29), jiebaRS 0.4.0, jiebaR 0.11.

## Acknowledgments

jiebaRS builds on the work of open-source projects:

- **[jieba-rs](https://github.com/messense/jieba-rs)**: messense and
  contributors for the Rust port of the Jieba engine.
- **[jiebaR](https://github.com/qinwf/jiebaR)**: qinwf for the original
  R package that jiebaRS replaces.
- **[extendr](https://github.com/extendr/extendr)**: the extendr team
  for making Rust–R interoperability practical.
- The broader **Rust** and **R** communities.

## License

MIT license
