# Luna-1215 v0.2.0

This release is the current Luna-1215 model and Mac app. The previous v0.1.0
release contains historical v14 assets.

## Highlights

- Current model name: **Luna-1215** (internal v19/v21-50 adapter merge).
- GGUF Q4_K_M, about 1.8GB.
- Mac app with persistent SQLite FTS5 retrieval instead of rebuilding an
  in-memory BM25 index on every query.
- Hidden search tags remain hidden from users.
- Identity, arithmetic, general chat, recent context, and first-message
  questions have separate handling.
- Output guards reject exact echo and unsupported "you just said..." claims.
- 1M-record external memory retrieval tested.

## Measurements on the release machine

Apple M5 Pro, 64GB.

```text
Daily chat (20 prompts, Qwen2.5-7B judge 1-5):
  Qwen2.5-3B-Instruct  4.45
  Qwen2.5-7B-Instruct  4.30
  Hermes-4-14B         4.10  (20/20 tag leakage)
  Luna-1215            3.75
  v14                  1.40

40-question memory QA:
  v14                  0.520 (22/40)
  Luna-1215            0.485 (21/40)
  Qwen2.5-7B           0.400 (10/40)
  Qwen2.5-3B           0.343 (4/40)
  Hermes-4-14B         0.277 (3/40)

1M-record FTS5 retrieval:
  top-1 20/20, database about 616MB, p50 about 1.3s
```

## Known limits

- 1M means external memory records, not native 1M-token context.
- The model's configured context maximum is 32,768.
- Daily chat is less natural than Qwen2.5-3B/7B.
- Android/iOS were not rebuilt for this release.
- The 40-question memory benchmark is small; the LLM judge is one of the
  compared base models.

## License

New code and training code: Apache-2.0.  
Qwen2.5-3B-Instruct base, Luna-L1-Ultra-3B, Luna-Ultra-1214 (v14), and
Luna-1215 weights and builds containing them: Qwen Research License
Agreement, non-commercial only. Include `LICENSE-QWEN-RESEARCH.txt` and
`NOTICE` with model distribution. **Improved using Qwen.**
