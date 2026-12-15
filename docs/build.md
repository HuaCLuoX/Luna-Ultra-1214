# Build roadmap

## Current verified artifacts

- Luna-1215 converted to Q4_K_M GGUF (about 1.8GB).
- Mac app built with the GGUF and a persistent SQLite FTS5 index.
- Web UI in `web/index.html`.
- 1M-record FTS5 retrieval benchmark passed.
- Hiding search and recent-memory regression implemented in the Rust app.

## Next phases

1. Rebuild Android APK with the Luna-1215 model and FTS5 app.
2. Rebuild and verify the iOS/iPad project with Luna-1215.
3. Update GitHub Release v0.2.0 with the final package and license files.
4. Improve general chat training data; keep the 1M external-memory path.

## Toolchain

```text
Node 26.15
pnpm 11.28
Rust 1.100 / Cargo
llama.cpp (Homebrew)
JDK 27
Android SDK + NDK
Xcode: not installed on this machine
```

## Mac build

```bash
pnpm install
pnpm tauri build --bundles app
```

The app expects the GGUF at `src-tauri/resources/model.gguf`. For a model
release, the bundled file is the fused `Luna-1215-Q4_K_M.gguf`.
