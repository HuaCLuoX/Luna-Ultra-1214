# Architecture

## Data flow

```text
User message
  -> SQLite recent turns
  -> model emits hidden <search> keywords
  -> SQLite + BM25 over old history
  -> model reads retrieved snippets + recent turns
  -> answer shown to user
```

The user never sees `<search>` or memory DB details.

## Memory model

- Raw dialogue turns are append-only.
- The hidden search index is persisted SQLite (BM25).
- Raw history is never deleted by summaries.
- v14 layered memory is the reference behavior; the Rust core will port it incrementally.
- The current Python v14 runtime is a reference implementation, not the mobile deployment target.

## Cross-platform runtime

Target stack:

```text
UI: React or static web UI in a Tauri 2 shell
Core: Rust
Inference: llama.cpp + GGUF
Memory: SQLite + BM25
```

The same GGUF model is used on macOS, Android, iPhone and iPad.  
Platform builds and signing are separate; iOS/iPad builds need Xcode and a signing identity.

## Repository boundaries

- `web/`: Chatbox-style UI prototype.
- `scripts/`: model conversion and release helpers.
- `docs/`: build and platform notes.
- `models/`: manifests only; GGUF weights go to GitHub Releases.

## Reference runtime

The current v14 Python runtime lives in the local working directory while the Rust core is being built. It is not meant to be the final four-platform runtime.
