#!/usr/bin/env bash
# Convert a Luna-InfiniteChat-v14 package to Q4_K_M GGUF without touching
# the source model/package. Requires mlx-lm, torch, gguf, llama.cpp tools.
set -euo pipefail

# Override these paths for your machine.
BASE_MODEL="${BASE_MODEL:-/Users/huac/Documents/deepseek-harness/default-workspace/Luna-L1-Ultra-3B/models/Luna-MLX}"
V14_ROOT="${V14_ROOT:-/Users/huac/Documents/deepseek-harness/default-workspace/luna-longctx/v14-official/Luna-InfiniteChat-v14}"
WORK="${WORK:-$(pwd)/gguf-work}"
PY="${PY:-python3}"

mkdir -p "$WORK"
if [ ! -d "$WORK/v14-model" ]; then cp -R "$V14_ROOT/model" "$WORK/v14-model"; fi
if [ ! -d "$WORK/v14-adapter" ]; then cp -R "$V14_ROOT/adapter" "$WORK/v14-adapter"; fi

# 1. Dequantize the fused model on a copy.
if [ ! -d "$WORK/dq" ]; then
  "$PY" -m mlx_lm.fuse \
    --model "$BASE_MODEL" \
    --adapter-path "$WORK/v14-adapter" \
    --dequantize \
    --save-path "$WORK/dq"
fi

# 2. Fetch llama.cpp conversion scripts into the work directory only.
if [ ! -d "$WORK/llama-src" ]; then
  curl -sS -L --max-time 180 "https://codeload.github.com/ggml-org/llama.cpp/tar.gz/refs/heads/master" -o "$WORK/llama-src.tar.gz"
  mkdir -p "$WORK/llama-src"
  tar -xzf "$WORK/llama-src.tar.gz" -C "$WORK/llama-src" --strip-components=1
fi

# 3. F16 GGUF.
"$PY" "$WORK/llama-src/convert_hf_to_gguf.py" "$WORK/dq" \
  --outfile "$WORK/Luna-Ultra-1214-v14-f16.gguf" --outtype f16

# 4. Q4_K_M for mobile.
llama-quantize "$WORK/Luna-Ultra-1214-v14-f16.gguf" \
  "$WORK/Luna-Ultra-1214-v14-Q4_K_M.gguf" Q4_K_M

shasum -a 256 "$WORK/Luna-Ultra-1214-v14-Q4_K_M.gguf"

echo "Release asset: $WORK/Luna-Ultra-1214-v14-Q4_K_M.gguf"
