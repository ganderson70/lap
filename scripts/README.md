# Scripts

Utility scripts for the Lap project.

## 1. download_models

Downloads AI model files (CLIP + InsightFace) required for the app to `src-tauri/resources/models/`. The Bash script pins model revisions and verifies SHA-256 before reusing cached files or publishing new downloads; a mismatch stops the build. The PowerShell script retains its existing existence-only cache behavior.

### Usage

**macOS / Linux:**
```bash
./scripts/download_models.sh
```

**Windows (PowerShell):**
```powershell
.\scripts\download_models.ps1
```

### Models Downloaded

| Model | Source | Purpose |
|-------|--------|---------|
| `tokenizer.json` | OpenAI CLIP ViT-B/32 | Text tokenization |
| `text_model.onnx` | CLIP ViT-B/32 (quantized) | Text embedding |
| `vision_model.onnx` | CLIP ViT-B/32 (quantized) | Image embedding |
| `det_500m.onnx` | InsightFace Buffalo-S | Face detection |
| `w600k_mbf.onnx` | InsightFace Buffalo-S | Face recognition |

## 2. download_ffmpeg_sidecar

Downloads FFmpeg and FFprobe sidecar binaries for the current platform into `src-tauri/resources/ffmpeg/`. This ensures the packaged app can include the sidecar binaries with releases built from source.

The Bash script pins numeric GitHub asset IDs and verifies SHA-256 for both existing Linux architectures, including pre-staged files. Other platforms retain their existing release URLs without checksum verification. Fresh downloads fail on HTTP errors and use temporary files before promotion. See [build-input provenance and checksum maintenance](../contrib/aur/README.md); this does not add Arch ARM packaging support.

### Usage

**macOS / Linux:**
```bash
./scripts/download_ffmpeg_sidecar.sh
```

**Windows (PowerShell):**
```powershell
.\scripts\download_ffmpeg_sidecar.ps1
```

### Sidecar Files Downloaded

| Platform | Files |
|----------|-------|
| macOS Intel | `ffmpeg-x86_64-apple-darwin`, `ffprobe-x86_64-apple-darwin` |
| macOS Apple Silicon | `ffmpeg-aarch64-apple-darwin`, `ffprobe-aarch64-apple-darwin` |
| Linux x86_64 | `ffmpeg-x86_64-unknown-linux-gnu`, `ffprobe-x86_64-unknown-linux-gnu` |
| Linux aarch64 | `ffmpeg-aarch64-unknown-linux-gnu`, `ffprobe-aarch64-unknown-linux-gnu` |
| Windows x86_64 | `ffmpeg-x86_64-pc-windows-msvc.exe`, `ffprobe-x86_64-pc-windows-msvc.exe` |

## Downloader integrity regression tests

Run `python -m unittest discover` from the repository root to discover the downloader suite. For verbose downloader-only output, use `python -m unittest discover -s scripts/tests -v`.
These tests execute the actual Bash downloaders in temporary layouts, replacing only the network transport to exercise corrupt caches, corrupt successful responses, and failed transfers. Real upstream clean-download/cache smoke evidence is recorded in the Phase 1 verification artifact under `.context/`.

`.github/workflows/test-downloaders.yml` runs Bash syntax checks and the downloader-only suite on Linux and macOS for pull requests and `main` pushes that change `scripts/**` or that workflow. It also supports manual dispatch. The suite uses no upstream downloads or build secrets.

## Optional offline Qwen keywords

On Apple silicon Macs, Lap can use a local MLX copy of Qwen2.5-VL-3B-Instruct for keyword suggestions. The optional model download is about 3.1 GB. The following setup uses Python 3.12 and was tested on macOS 27.

Run these commands while online to install the runtime and download the model. For a debug build, use `com.julyx10.lap.debug` in the path.

```bash
qwen_dir="$HOME/Library/Application Support/com.julyx10.lap/qwen"
mkdir -p "$qwen_dir"
python3.12 -m venv "$qwen_dir/venv"
"$qwen_dir/venv/bin/python" -m pip install "mlx-vlm==0.8.4"
"$qwen_dir/venv/bin/python" - "$qwen_dir/model" <<'PYTHON'
import sys
from huggingface_hub import snapshot_download

snapshot_download(
    "mlx-community/Qwen2.5-VL-3B-Instruct-4bit",
    revision="46d4cf06a06ffc1a766c214174f9cbed2f45bcab",
    allow_patterns=["*.json", "*.safetensors", "*.txt", "*.jinja"],
    local_dir=sys.argv[1],
)
PYTHON
```

Open **Edit tags**, choose **Qwen (local)**, and click **Suggest keywords**. Lap runs inference offline and passes only a locally available preview to the model process. Review the suggestions and save the tags you want.
