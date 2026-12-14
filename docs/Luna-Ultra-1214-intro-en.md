# Luna-Ultra-1214

> A local 3B chat model with a hidden retrieval layer and SQLite long-term memory.

## What it is not

```text
Not a native 1M-context model
Not long-term memory baked into the weights
Not a general-purpose search tool
Not a memory-management console for the user
```

## What it is

```text
A 3B local chat model that still chats normally
A hidden search layer controlled by the model
A persistent SQLite long-term memory
A chat interface that never shows <search> tags to the user
```

A user talks normally:

```text
User: Where did I put Lin Zhou's old pocket watch?
Luna: In the study in Linchuan.
```

Behind the scenes:

```text
The model decides to search
-> generates search keywords
-> queries SQLite / BM25
-> reads old snippets
-> answers with the 3B reader
```

The context is not extended by forcing a 1M attention window.  
The model's native context stays bounded; the external memory can keep growing.

## Theory being tested

This project is not about forcing a 3B model to attend to 1M tokens. It tests a different route:

> Long-term memory does not have to live inside the attention window. Put old memories in an external database, teach the model when to search, what to search for, and how to answer from retrieved snippets. The model remains a chat model.

Working assumptions:

1. The model keeps a bounded native context (position limit 32K; current training window 2K).
2. History beyond that window is stored in SQLite external memory rather than forced into the prompt.
3. When needed, the model emits a hidden search action; the system retrieves old memories and returns them to the model for reading.
4. The user only sees a normal chat reply, never the search tag or database operations.
5. If the approach works, the same 3B model can handle longer history as external memory grows, without baking all memory into the weights.

The important point is not "shipping a search tool". The model itself must own:

```text
decide whether to search
generate the query
read the retrieved snippets
decide how to answer
```

## Why this route

A 3B model cannot realistically consume hundreds of thousands of tokens directly:

```text
memory / VRAM is insufficient
training length is insufficient
small models lose information in ultra-long contexts
```

So Luna-Ultra-1214 splits memory into two layers:

```text
Native context: 32K position limit (current training window 2K)
Out-of-window memory: local SQLite, retrieved internally by the model when needed
```

The search action is part of the model's behavior, not a generic search API wrapper.

## Same-machine comparison

Test conditions: Apple M5 Pro, 64GB RAM, MLX; the same 40 Chinese TimlMemBench memory questions; identical memory items directly placed in each prompt, without external retrieval; measuring memory reading and answer quality.

Comparison rows use original base weights, not local fine-tuned versions; Luna-Ultra-1214 is this project's model.

| Model | Parameters | Memory F1 | F1>=0.5 | Output speed |
| --- | ---: | ---: | ---: | ---: |
| Qwen2.5-1.5B-Instruct | 1.5B | 0.387 | 15/40 | 225.8 tok/s |
| Qwen2.5-3B-Instruct | 3B | 0.343 | 4/40 | 122.9 tok/s |
| Luna-Ultra-1214 | 3B | **0.523** | **22/40** | **121.5 tok/s** |
| Qwen2.5-7B-Instruct | 7B | 0.400 | 10/40 | 63.6 tok/s |
| Hermes-4-14B-abliterated | 14B | 0.277 | 3/40 | 32.1 tok/s |

On this memory QA subset:

```text
The 3B Luna-Ultra-1214 has higher memory F1 than the original Qwen2.5 and Hermes-4 controls
It generates at ~121.5 tok/s, about 1.9x Qwen2.5-7B and 3.8x Hermes-4-14B
```

This does not mean "3B beats every 7B/14B model everywhere":

```text
Only 40 questions
One memory QA subset
The comparison models were not trained for this project's memory task
F1 is a proxy, not a full official evaluation
```

> Test scope: these results come from one Apple M5 Pro 64GB machine, MLX, and specific model/runtime versions. Other devices, memory sizes, quantization formats, inference backends, or model batches may produce different results.

Full test details:

- [Comparison report](Luna-Ultra-1214-comparison-report.md)

## Context and memory length

| Item | Luna-Ultra-1214 |
| --- | --- |
| Architecture | Qwen2, 3B, 4-bit |
| Weights | ~1.6GB, MLX / GGUF Q4_K_M |
| Native position limit | 32,768 (config) |
| Training length | 2K |
| Native context | 32K position limit (current training window 2K) |
| Out-of-window memory | SQLite + BM25, tested to 100,000 synthetic records |

Record-count note: 100,000 is the number of memory records, not a token count. The earlier 10,000-record test was roughly 1M-token scale. No 1,000,000-record test has been run.

100,000-record retrieval result:

```text
Top-1 retrieval: 20/20
After restart: 20/20
Query p50: ~459ms
```

This is external memory retrieval, not an attention-window extension.  
Accurate description:

> Luna-Ultra-1214 is a 3B chat model with scalable external memory, not a native 1M-context model.

## Verified results

### Mechanism

- Hidden search was verified in the macOS app: an old fact was placed outside the last 10 messages, 12 newer filler messages were inserted, and the app still answered: "in the study in Linchuan".
- Model identity, ordinary chat, and SQLite conversation storage were verified in the macOS app.
- The Android aarch64 debug APK launched on an Android 14 arm64 emulator and completed an identity reply.
- The SQLite hidden-search code path was actually triggered in the macOS app and returned the correct old fact.

### This model's benchmark results

| Test | Result | Scope |
| --- | --- | --- |
| TimlMemBench dev | 64.7% (133 questions) | offline heuristic |
| TimlMemBench holdout answerable | 58.1% (117 questions) | offline heuristic |
| Strict chat regression | 7/7 | function, routing, hidden tags |
| v14 test suite | 65 passed | 1 skipped due missing base model |
| Official test suite | 16 passed | official release validation |
| 10,000 synthetic memory records | top-1 20/20 | retrieval test |
| 100,000 synthetic memory records | top-1 20/20; after restart 20/20 | retrieval test |

### Built artifacts

- macOS: Tauri 2 + Rust + llama.cpp + SQLite; built and verified.
- Android: aarch64 debug APK; built and verified on an Android 14 arm64 emulator.
- iOS / iPad: Xcode project generated; not compiled locally because full Xcode is unavailable.
- GitHub Actions: macOS / Android / iOS Simulator build workflow is configured.

### Not yet verified

```text
No 1,000,000-record memory test
No full 979-question official TimlMemBench run
The native 32K window has not been benchmarked end-to-end on its own
iOS/iPad has not been compiled on a local device
Raw-native Supersede, multi-evidence and temporal-state cases are not fully solved
```

## Engineering status

```text
macOS: Tauri 2 + Rust + llama.cpp + SQLite, built and verified
Android: aarch64 debug APK, verified on an Android 14 arm64 emulator
iPhone / iPad: Xcode project generated; requires Xcode or GitHub Actions
GitHub Actions: configured for macOS / Android / iOS Simulator builds
```

The app loads the GGUF model through llama.cpp; it does not load an external model from LM Studio.  
On Android, the model is copied from the APK asset to the app data directory and then loaded.

Suggested minimum requirements:

```text
macOS: Apple Silicon, 16GB RAM
iPhone / iPad: 8GB RAM, iOS 17+
Android: arm64, 8GB RAM, Android 11+
```

The 3B Q4 model is about 1.8GB; the application footprint is roughly 2.5GB. Low-memory devices still need real-device testing.

## Open source

- Source: [HuaCLuoX/Luna-Ultra-1214](https://github.com/HuaCLuoX/Luna-Ultra-1214)
- New project code and training code: Apache-2.0
- Qwen2.5-3B-Instruct base weights, Luna-L1-Ultra-3B, Luna-Ultra-1214 v14 weights, and builds containing them: Qwen Research License (non-commercial only)
- Base model source: https://huggingface.co/Qwen/Qwen2.5-3B-Instruct
- Commercial use of the Qwen base or its derivative weights requires a separate license from Alibaba Cloud
- Distribution of the model/builds must include `LICENSE-QWEN-RESEARCH.txt` and `NOTICE`, and product documentation must retain "Improved using Qwen"
- Comply with applicable export controls and the Rules of Use; commercial use is not permitted
- Required attribution: *Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved.*
- Third-party components retain their own licenses: llama.cpp, Tauri, TimlMemBench

**Improved using Qwen.**

Model weights are not stored in Git; they are published as GitHub Releases.  
Release assets include:

```text
macOS app zip
Android APK (split assets)
GGUF Q4_K_M
iOS Xcode project
SHA256SUMS
```

## Current limits

```text
Raw-native Supersede remains 0
Some long-term-memory governance axes remain weak
Basic multi-evidence tasks still fail
Current scoring uses an offline heuristic
Query latency grows after 100k records
iOS/iPad has not been compiled locally
```

It is a runnable, testable engineering version, not a claim that long-term memory is completely solved.

## One line

**Luna-Ultra-1214 is not a model with a longer forced context: it is a 3B chat model that goes and finds its own older memories.**
