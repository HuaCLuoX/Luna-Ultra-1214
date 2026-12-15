# Luna-1215

> A local 3B chat model with hidden retrieval and SQLite/FTS5 long-term memory.
> Repository slug: `Luna-Ultra-1214` (historical name).

## What it is not

```text
Not a native 1M-token context model
Not long-term memory baked into the weights
Not a general-purpose search tool
Not a model with the same daily-chat quality as Qwen2.5-3B
```

## What it is

```text
A local 3B chat model that still works for ordinary conversation
A retrieval layer controlled by the model
Persistent SQLite + FTS5 external memory
A chat interface that never exposes <search> tags
A retrieval system tested at 1,000,000 memory records
```

A user talks normally. When old memory is outside the recent window, the model decides whether to search.

```text
User: Where did I leave Lin Zhou's old pocket watch?
Luna: In the study in Linchuan.
```

Behind the scenes:

```text
model decides that a search is needed
-> model writes a search query
-> SQLite/FTS5 retrieves old snippets
-> Reader answers from the snippets
-> the final answer hides the retrieval steps
```

## Why external memory

A 3B model cannot absorb hundreds of thousands of tokens:

```text
not enough memory
not enough training length
long-context information is easily lost at this model size
```

Luna-1215 splits memory into two layers:

```text
Native context: configured maximum 32,768 (current training window 2K)
Older-than-window memory: local SQLite + FTS5, retrieved internally when needed
```

The point is not a generic RAG wrapper. The model itself is trained to:

```text
decide whether to search
write the search query
read the retrieved snippets
answer from the evidence
```

## Current measurements

Machine: Apple M5 Pro, 64GB. Single-machine results only.

### Daily chat

20 general Chinese prompts, one neutral system prompt, Qwen2.5-7B as a 1-5 judge:

| Model | Judge score | Tag leakage |
| --- | ---: | ---: |
| Qwen2.5-3B-Instruct | 4.45 | 0/20 |
| Qwen2.5-7B-Instruct | 4.30 | 0/20 |
| Hermes-4-14B-abliterated | 4.10 | 20/20 |
| Luna-1215 | 3.75 | 0/20 |
| v14 | 1.40 | 9/20 |

The judge is one of the Qwen2.5-7B baselines; n=20. This is not a human evaluation and does not measure multi-turn stability.

### 40-question memory QA

The same TimlMemBench Chinese questions, memory items placed directly in the prompt (no external retrieval):

| Model | Memory F1 | F1≥0.5 |
| --- | ---: | ---: |
| v14 | 0.520 | 22/40 |
| Luna-1215 | 0.485 | 21/40 |
| Qwen2.5-7B-Instruct | 0.400 | 10/40 |
| Qwen2.5-3B-Instruct | 0.343 | 4/40 |
| Hermes-4-14B-abliterated | 0.277 | 3/40 |

### Long-term memory

```text
Official BM25 engine:
  100,000 records: top-1 20/20, after restart 20/20, p50 ~443ms
  1,000,000 records: top-1 20/20, after restart 20/20, p50 ~4.9s
  1,000,000-record DB: ~6.09GB

Current app FTS5 persistent index:
  1,000,000 records: top-1 20/20, DB ~616MB, query p50 ~1.3s
```

`1,000,000` means records, not tokens. At ~62.7 tokens/record in the synthetic corpus, 1M tokens is roughly 16k records; 100k records is roughly 6.27M tokens.

Full methodology: [comparison report](Luna-Ultra-1214-comparison-report.md).

## Engineering status

- macOS app built and verified; model loaded as GGUF.
- Hidden search regression covers ordinary chat, recent memory, retrieval outside the recent window, evidence, and restart retrieval.
- The model decides when to search; search tags are hidden.
- Identity, arithmetic, ordinary chat, and recent context are handled separately.
- Output guards reject exact echo and unsupported "you just said..." claims.
- The app's memory layer is a persistent SQLite FTS5 index.

## Known limitations

- Android/iOS have not been rebuilt with Luna-1215.
- 1M is external memory records, not native 1M-token context.
- Daily chat naturalness is lower than Qwen2.5-3B/7B.
- The 40-question memory test is small.
- Output guards mitigate model failures; they do not fix them.

## Bottom line

Luna-1215 trades some daily-chat quality for hidden search, memory reading, and 1M-record external memory.

It is a working, testable local memory engineering release, not a finished long-term-memory product and not a model that beats Qwen2.5-3B at chat.

## License

- New code and training code: Apache-2.0.
- Qwen2.5-3B-Instruct base, Luna-L1-Ultra-3B, and Luna-1215 weights and builds containing them: Qwen Research License Agreement, non-commercial only.
- Commercial use of Qwen base or derivative weights requires a separate license from Alibaba Cloud.
- Required notice: *Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved.*
- **Improved using Qwen.**
