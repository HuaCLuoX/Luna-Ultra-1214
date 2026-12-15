# Architecture

## Data flow

```text
User message
  -> read recent turns (excluding fallback noise)
  -> model decides whether old memory is needed
  -> model emits hidden <search> keywords
  -> SQLite + FTS5 retrieves old snippets
  -> Reader answers from snippets
  -> fallback to neutral chat if Reader abstains
  -> output guard rejects echo / unsupported "you just said..." claims
  -> answer shown to user
```

The user never sees `<search>` or memory DB details.

## Memory model

- Raw dialogue turns are append-only.
- The hidden search index is a persistent SQLite FTS5 virtual table (`docs_fts`).
- Chinese text is tokenized into unigrams+bigrams; ASCII words are lowercased.
- FTS5 uses SQLite's `bm25()` ranking; the query is an OR over tokens.
- Index writes happen when a turn is stored; existing docs are backfilled at startup.
- Recent-turn context is filtered so previous fallback strings do not poison chat.
- Raw history is not replaced by summaries in the current Mac app.
- Historical v14 Python runtime is a reference implementation, not the mobile deployment target.

## Cross-platform runtime

Target stack:

```text
UI: static web UI in a Tauri 2 shell
Core: Rust
Inference: llama.cpp + GGUF
Memory: SQLite + FTS5
```

The same GGUF model is used on macOS, Android, iPhone and iPad.
Platform builds and signing are separate; the current verified Luna-1215 build
is macOS. Android/iOS need rebuilding with the new model.

## Repository boundaries

- `web/`: Chatbox-style UI.
- `scripts/`: model conversion and release helpers.
- `docs/`: build, benchmark, and platform notes.
- `models/`: manifests only; GGUF weights go to GitHub Releases.

## Current Mac app behavior

- `SYSTEM_QUERY` decides whether to emit `<search>`.
- `SYSTEM_READER` answers only from retrieved snippets.
- `SYSTEM_CHAT` is neutral (not a fixed persona).
- Exact echo and unsupported recollection claims are rejected by an output guard.
- The “first message in this session” question reads the first user turn directly.
- A prebuilt runtime is installed at `/Applications/Luna-1215.app`.
