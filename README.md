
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

**jiebaRS** 是 [jiebaR](https://github.com/qinwf/jiebaR) 的 Rust
后端替代实现，用于中文分词、词性标注和关键词提取。它使用
[jieba-rs](https://github.com/messense/jieba-rs)
作为分词引擎，带来了现代化的性能与可维护性。

多年前，[qinwf](https://github.com/qinwf) 基于 cppjieba 创建了
jiebaR，长期以来一直是 R 语言中文分词的首选工具。然而，qinwf 已停止维护
jiebaR，并且 jiebaR 已被
[CRAN](https://CRAN.R-project.org/package=jiebaR)
移除，无法直接安装。这给 R
语言的教学与研究带来了不便和困扰。因此，基于功能完善、性能出色、
持续维护的 Rust jieba-rs crate，我开发了 **jiebaRS**，为 R
用户提供一个现代化、易用的中文分词工具， 并尽可能保持与原 jiebaR API
的兼容性。

## 安装

### 从 CRAN 安装

你可以从 CRAN 安装 jiebaRS 的发布版本：

``` r
install.packages("jiebaRS")
```

> 如果您使用 Linux，您可以尝试从
> [P3M](https://packagemanager.posit.co/client/#/repos/cran/packages/jiebaRS/overview)
> 为不同的 Linux 发行版安装预编译的二进制文件，避免从源代码编译。

### R-universe / R-multiverse

R-universe 和 R-multiverse 上提供了预编译的二进制包：

``` r
# R-universe
install.packages("jiebaRS", repos = "https://yousa-mirage.r-universe.dev")

# R-multiverse
install.packages("jiebaRS", repos = "https://community.r-multiverse.org")
```

### 从源码安装

使用 [pak](https://pak.r-lib.org/) 从源码安装：

``` r
pak::pak("Yousa-Mirage/jiebaRS")
```

> **注意：** 从源码构建需要 Rust 工具链来编译 Rust 后端。

## 用法

``` r
library(jiebaRS)
```

### 分词

创建一个 worker 并对文本进行分词：

``` r
cutter <- worker()
segment("南京市长江大桥", cutter)
#> [1] "南京市"   "长江大桥"
```

批量分词支持多个字符串，通过 `batch`
参数控制聚合方式。当输入多于一个字符串时，会自动并行分词，速度远超
jiebaR。

``` r
texts <- c("南京市长江大桥。", "这是一个测试，小明很聪明。")

# list：每个输入字符串对应一个字符向量
segment_batch(texts, cutter, batch = "list")
#> [[1]]
#> [1] "南京市"   "长江大桥"
#> 
#> [[2]]
#> [1] "这是" "一个" "测试" "小明" "很"   "聪明"

# flatten：所有词元拼接为一个向量
segment_batch(texts, cutter, batch = "flatten")
#> [1] "南京市"   "长江大桥" "这是"     "一个"     "测试"     "小明"     "很"      
#> [8] "聪明"

# data.frame：doc_id + word 两列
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

如果你想对一段很长的文本进行并行分词，可以先将其拆分为 32~128
个片段，再使用 `segment_batch()`。

### 词性标注

使用 `tagging()` 函数为分词结果标注词性（POS）标签：

``` r
tagger <- worker(type = "tag")

# 默认：命名向量（词为名称，标签为值）
tagging("这是一个测试，小明很聪明。", tagger)
#> 这是 一个 测试 小明   很 聪明 
#>  "v"  "m" "vn" "nr" "zg"  "a"

# data.frame：term + tag 两列
tagging("这是一个测试，小明很聪明。", tagger, format = "data.frame")
#>   term tag
#> 1 这是   v
#> 2 一个   m
#> 3 测试  vn
#> 4 小明  nr
#> 5   很  zg
#> 6 聪明   a

# legacy：jiebaR 风格（词为值，标签为名称）
tagging("这是一个测试，小明很聪明。", tagger, format = "legacy")
#>      v      m     vn     nr     zg      a 
#> "这是" "一个" "测试" "小明"   "很" "聪明"
```

### 关键词提取

使用 `keywords()` 函数通过 TF-IDF 提取关键词：

``` r
keys <- worker(type = "keywords", topn = 3)

text <- "今天纽约的天气真好啊，京华大酒店的张尧经理吃了一只北京烤鸭。后天纽约的天气不好，昨天纽约的天气也不好，北京烤鸭真好吃。"

# 命名数值向量（关键词 -> 权重）
keywords(text, keys)
#>  北京烤鸭      纽约      天气 
#> 1.2514383 1.0095837 0.9689916

# 含 term + weight 两列的数据框
keywords_df(text, keys)
#>       term    weight
#> 1 北京烤鸭 1.2514383
#> 2     纽约 1.0095837
#> 3     天气 0.9689916
```

你也可以使用 `textrank()` 函数基于 TextRank 算法提取关键词。该功能在
Python 的 [jieba](https://github.com/fxsjy/jieba) 库中可用，但原来的
jiebaR 中没有提供该功能。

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

批量提取同样支持多个字符串：每个字符串视为一篇文档，并行提取，每篇最多返回
`topn` 个关键词。处理大量文档时，比逐个调用 `keywords()` 快约 7 倍。

``` r
docs <- c(
  "今天纽约的天气真好啊，京华大酒店的张尧经理吃了一只北京烤鸭。",
  "后天纽约的天气不好，昨天纽约的天气也不好，北京烤鸭真好吃。"
)

# list：每篇文档对应一个结果
keywords_batch(docs, keys)
#> [[1]]
#>  北京烤鸭      张尧    大酒店 
#> 1.2514383 1.1954768 0.9569944 
#> 
#> [[2]]
#>     纽约     天气 北京烤鸭 
#> 1.346112 1.291989 1.251438

# flatten + data.frame：doc_id + term + weight 三列
keywords_batch(docs, keys, format = "data.frame", batch = "flatten")
#>   doc_id     term    weight
#> 1      1 北京烤鸭 1.2514383
#> 2      1     张尧 1.1954768
#> 3      1   大酒店 0.9569944
#> 4      2     纽约 1.3461116
#> 5      2     天气 1.2919888
#> 6      2 北京烤鸭 1.2514383

# textrank_batch() 用法相同；keywords_df() / textrank_df() 也会为多篇文档加上 doc_id
textrank_df(docs, ranker)
#>   doc_id term    weight
#> 1      1 经理 1.0000000
#> 2      1 真好 0.9672115
#> 3      1 京华 0.9533896
#> 4      2 不好 1.0000000
#> 5      2 天气 0.9730441
#> 6      2 纽约 0.8520106
```

### 自定义词典

加载自定义**主词典**（`dict`，替换内置词典）或**用户词典**（`user`，追加到主词典）。两个文件都使用如下行格式：`word [freq] [tag]`。

``` r
# 用户词典：向默认词典添加新词
user_file <- withr::local_tempfile()
writeLines(c("量子机器狗 1000 n", "超导量子比特 1000"), user_file, useBytes = TRUE)

cutter2 <- worker(user = user_file)
segment("量子机器狗和超导量子比特", cutter2)
#> [1] "量子机器狗"   "和"           "超导量子比特"
```

使用 `new_user_word()`（别名：`add_word()`）动态添加词语：

``` r
cutter3 <- worker()
segment("量子机器狗和超导量子比特", cutter3)
#> [1] "量子" "机器" "狗"   "和"   "超导" "量子" "比特"

new_user_word(cutter3, "量子机器狗", tags = "n")
add_word(cutter3, "超导量子比特", tags = "n")  # 别名
segment("量子机器狗和超导量子比特", cutter3)
#> [1] "量子机器狗"   "和"           "超导量子比特"
```

也可以直接导入输入法词库。支持 `.scel`、`.qcel`、`.qpyd`、`.bdict` 和
`.bcd` 格式，函数会根据文件扩展名自动选择解析器。词库中的词会直接添加到
现有 worker；默认不使用输入法词库中的编码和权重，也不设置词性标签。

``` r
cutter_cidian <- worker()
import_cidian(cutter_cidian, "dictionary.scel")
segment("词库中的词语", cutter_cidian)

# 也可以为导入的词统一设置词性标签
import_cidian(cutter_cidian, "dictionary.qcel", tag = "n")

# 直接读取词库中的词和编码
dictionary <- read_cidian("dictionary.scel")
head(dictionary)
```

### 停用词

通过 `stop_word` 参数以字符向量形式提供停用词，或通过 `stop_word_file`
参数 以文件路径形式提供。停用词会从分词和关键词提取结果中过滤掉。

jiebaRS 内嵌了三份来自
[Northriven/Stopwords](https://github.com/Northriven/Stopwords)
的停用词表，可按需传给 `stop_word`：

- `stopwords_cn`：汇总的中文停用词表
- `stopwords_en`：常用的英文停用词表
- `stopwords_full`：汇总的中英文停用词表

``` r
cutter4 <- worker(stop_word = stopwords_cn)
segment("这是一个关于中文分词的测试", cutter4)
#> [1] "这是" "中文" "分词" "测试"
```

### 自定义 IDF + `get_idf()`

从你自己的已分词语料库计算 IDF 词典，然后用于 TF-IDF 关键词提取：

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

### 词频与 N-gram

提供两个小巧实用的函数用于词频统计和 n-gram 计数：

``` r
tokens <- segment("南京市长江大桥南京市", worker())

# 词频
freq(tokens)
#>       char freq
#> 1   南京市    2
#> 2 长江大桥    1

# 按词频降序排列
freq(tokens, sort = TRUE)
#>       char freq
#> 1   南京市    2
#> 2 长江大桥    1

# N-gram 计数（默认：二元组）
count_ngrams(tokens, n = 2)
#>              term n count
#> 1 南京市 长江大桥 2     1
#> 2 长江大桥 南京市 2     1

# 多个 n 值，以命名向量返回
count_ngrams(tokens, n = 1:2, format = "vector")
#>          南京市        长江大桥 南京市 长江大桥 长江大桥 南京市 
#>               2               1               1               1
```

## 与 jiebaR 的比较

jiebaRS 与 jiebaR 都基于 jieba 的分词算法，但在 Rust 后端（jieba-rs）和
C++
后端（cppjieba）的实现上不可避免地存在细微差异。以下是使用《围城》和《红楼梦》全文作为测试语料的实测结果。

### 分词结果相似度

两个包均使用默认设置，统计时去掉了只含空白的词元。词元数差异为 jiebaRS
相对 jiebaR 多出的比例。

| 语料 | 字符数 | jiebaRS 词元数 | jiebaR 词元数 | 词元数差异 | jiebaRS 词条数 | jiebaR 词条数 | 词表 Jaccard | 切分边界 F1 |
|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 《围城》 | 246,625 | 128,985 | 128,849 | 0.11% | 18,375 | 18,793 | 0.929 | 0.968 |
| 《红楼梦》 | 855,342 | 451,792 | 451,109 | 0.15% | 44,634 | 45,595 | 0.865 | 0.941 |

去掉空白词元后，两者的词元总数相差 0.11%–0.15%，词表的 Jaccard 相似度为
0.865–0.929。为了直接比较切分位置，脚本另以 `symbol = TRUE`
分词，起止位置都相同的词元视为切分一致，以 jiebaR 为参照，F1 为
0.941–0.968。

差异主要来自未登录词（HMM）识别，关闭 HMM 后一致度可达 99.5%
以上。例如在《围城》中，jiebaRS 几乎总把主角名 `"鸿渐"`
识别为一个词（1,277 次），jiebaR 只识别出 703 次，其余切为 `"鸿"` +
`"渐"`；在《红楼梦》中，jiebaR 把 `"笑道"` 作为一个词（1,399
次），jiebaRS 则切为 `"笑"` + `"道"`。

### 分词性能

以下是 jiebaRS 与 jiebaR
在《围城》和《红楼梦》全文上的实测耗时（中位数）。每种输入方式都覆盖同一份全文：整本作为一个字符串、按段落拆分或按句子拆分。jiebaRS
分别测试了逐条调用和批量调用两种方式；jiebaR
则只能逐条调用。时间单位为毫秒（ms），加速比均相对于 jiebaR。

| 语料 | 任务 | 输入 | jiebaR | jiebaRS 逐条 | jiebaRS 批量 | 逐条加速比 | 批量加速比 |
|:---|:---|:---|---:|---:|---:|---:|---:|
| 《围城》 | 分词 | 整本（1 条） | 43.0 | 3.8 | 3.9 | 11.3x | 11.1x |
| 《围城》 | 分词 | 按段落（245 条） | 49.1 | 9.7 | 4.2 | 5.0x | 11.8x |
| 《围城》 | 分词 | 按句子（8,849 条） | 154.3 | 54.2 | 6.1 | 2.9x | 25.1x |
| 《围城》 | 词性标注 | 整本（1 条） | 59.2 | 6.9 | 7.0 | 8.6x | 8.4x |
| 《围城》 | 词性标注 | 按段落（245 条） | 61.2 | 17.7 | 6.9 | 3.5x | 8.9x |
| 《围城》 | 词性标注 | 按句子（8,849 条） | 155.6 | 220.2 | 29.3 | 0.7x | 5.3x |
| 《围城》 | 关键词提取 | 整本（1 条） | 54.7 | 13.1 | 13.2 | 4.2x | 4.1x |
| 《围城》 | 关键词提取 | 按段落（245 条） | 61.1 | 31.1 | 5.6 | 2.0x | 10.8x |
| 《红楼梦》 | 分词 | 整本（1 条） | 154.2 | 19.2 | 19.8 | 8.0x | 7.8x |
| 《红楼梦》 | 分词 | 按段落（2,654 条） | 216.2 | 60.1 | 19.5 | 3.6x | 11.1x |
| 《红楼梦》 | 分词 | 按句子（16,095 条） | 391.2 | 135.2 | 23.7 | 2.9x | 16.5x |
| 《红楼梦》 | 词性标注 | 整本（1 条） | 196.4 | 31.9 | 31.8 | 6.2x | 6.2x |
| 《红楼梦》 | 词性标注 | 按段落（2,654 条） | 237.0 | 131.6 | 35.6 | 1.8x | 6.7x |
| 《红楼梦》 | 词性标注 | 按句子（16,095 条） | 419.3 | 471.9 | 74.6 | 0.9x | 5.6x |
| 《红楼梦》 | 关键词提取 | 整本（1 条） | 177.9 | 50.9 | 50.8 | 3.5x | 3.5x |
| 《红楼梦》 | 关键词提取 | 按段落（2,654 条） | 250.2 | 312.7 | 17.8 | 0.8x | 14.1x |

整本单文本时，jiebaRS
会自动把长文本在不影响结果的位置拆分并行处理，分词比 jiebaR 快 7.8–11.1
倍、词性标注快 6.2–8.4 倍；关键词提取需要统计整篇文本、不做拆分，快
3.5–4.1 倍。对多条文本使用批量调用时，借助并行处理可快 5.3–25.1
倍。逐条调用时分词仍快 2.9–5.0
倍，但词性标注和关键词提取每次调用的固定开销较高，在大量很短的输入上可能比
jiebaR 更慢（最低 0.7x）。因此处理多条文本时，建议一次传入整个字符向量。

测试环境：Apple M5，macOS Golden Gate 27.2.1，R version 4.6.2
(2026-10-29)，jiebaRS 0.4.0，jiebaR 0.11。

## 致谢

jiebaRS 构建于以下开源项目的基础之上：

- **[jieba-rs](https://github.com/messense/jieba-rs)**：messense
  及贡献者对 Jieba 引擎的 Rust 移植。
- **[jiebaR](https://github.com/qinwf/jiebaR)**：qinwf 创建的原始 R
  包，jiebaRS 即为其替代实现。
- **[extendr](https://github.com/extendr/extendr)**：extendr 团队让 Rust
  与 R 的互操作变得切实可行。
- 更广泛的 **Rust** 与 **R** 社区。

## 许可证

MIT license
