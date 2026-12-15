"""Read a Lap preview from stdin and return local Qwen suggestions as JSON."""
import io
import json
import re
import sys
from contextlib import redirect_stdout
from pathlib import Path

from PIL import Image
from mlx_vlm import generate, load
from mlx_vlm.prompt_utils import apply_chat_template

with Image.open(io.BytesIO(sys.stdin.buffer.read())) as preview:
    photo = preview.convert("RGB")
    photo.thumbnail((1280, 1280))

with redirect_stdout(sys.stderr):
    model, processor = load(
        str(Path(sys.argv[1]).resolve(strict=True)), trust_remote_code=False, local_files_only=True
    )
    prompt = apply_chat_template(
        processor,
        model.config,
        "Give up to six short photo keywords, separated by commas. Focus on visible subjects and setting. "
        "Use specific terms only when clear. Output keywords only.",
        num_images=1,
    )
    result = generate(model, processor, prompt, [photo], max_tokens=64, temperature=0.0, verbose=False)

terms = [term.strip(" .-*\"") for term in re.split(r"[,\n]", result.text)]
print(json.dumps(terms))
