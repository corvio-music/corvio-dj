"""Keep pictures of how Corvio looks now in docs/history, small.

    python tools/keep.py 15-name wall=target/look/black_wall.png player=...

Then add the step to docs/history/README.md. The repository is public: only
the demo song and made-up music, never real covers or someone's own library.
"""
import os, sys
from PIL import Image

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
step = sys.argv[1]
for arg in sys.argv[2:]:
    name, path = arg.split("=", 1)
    out = f"{root}/docs/history/{step}-{name}.webp"
    if os.path.exists(out):
        sys.exit(f"{out} exists; history is not written over")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    im = Image.open(path).convert("RGB")
    im.save(out, lossless=True)
    if os.path.getsize(out) > 200_000:  # painted scenes
        im.save(out, quality=90)
    print(os.path.basename(out), os.path.getsize(out) // 1024, "KB")
