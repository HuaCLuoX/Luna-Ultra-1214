# Luna-Ultra-1214 v0.1.0

一个带有隐藏外部记忆的本地 3B 聊天应用。
Model/runtime: llama.cpp + GGUF Q4_K_M + SQLite + BM25.
License: Apache-2.0 (project code and released builds; third-party components keep their own licenses).

## Downloads

因 GitHub 上传链路容易对大文件断开，所有大文件按 100MB 分卷。

macOS app：

```bash
cat Luna-Ultra-1214-macOS.zip.part* > Luna-Ultra-1214-macOS.zip
```

Android debug APK：

```bash
cat Luna-Ultra-1214-Android-debug.apk.part* \
    Luna-Ultra-1214-Android-debug.apk.tail* \
    > Luna-Ultra-1214-Android-debug.apk
```

Standalone GGUF：

```bash
cat Luna-Ultra-1214-Q4_K_M.gguf.part* > Luna-Ultra-1214-Q4_K_M.gguf
```

iOS Xcode project and SHA256SUMS are single files.

## Signing

- macOS: unsigned local app.
- Android: debug signed, sideload only.
- iOS/iPad: open the Xcode project and use a free personal Apple ID team for your own devices, or CI.

## Benchmark

见仓库：

- `docs/Luna-Ultra-1214-comparison-report.md`
- `docs/Luna-Ultra-1214-intro.md`

## Known limits

- Not native 1M attention.
- Raw-native Supersede remains 0.
- Multi-evidence and temporal-state tasks are not fully solved.
- iOS/iPad not locally compiled (no full Xcode on build machine).


Benchmark caveat: the speed/memory numbers were measured on one Apple M5 Pro 64GB with MLX and specific model/runtime versions. Other devices, quantization formats, backends or model batches may differ.

Record-count note: the 100,000 scale is memory records, not tokens; the earlier 10,000-record test was roughly 1M-token scale. A 1,000,000-record test was not run.

English introduction: docs/Luna-Ultra-1214-intro-en.md
