"""Cuts one region out of a check's film frames and lays the cuts side by side on one sheet, six to a
row: to watch a moment closely (Brooks Falls' pool bear going under, a leap's climb) at full size.

    python3 tools/toys/brooks/crops.py <film dir> <out.png> <x0> <y0> <x1> <y1> <first> <last> <step>

`film dir` is a played plan's `film/` (`<toy>-check play <plan> <out>`, a plan with "film"); the region is
in the frames' pixels; frames `first` to `last` (not included), every `step`th.
"""

import sys

from PIL import Image


def main() -> None:
    d, out = sys.argv[1], sys.argv[2]
    x0, y0, x1, y1, a, b, step = (int(v) for v in sys.argv[3:10])
    cuts = [Image.open(f"{d}/{i:04d}.png").crop((x0, y0, x1, y1)) for i in range(a, b, step)]
    w, h = cuts[0].size
    cols = min(len(cuts), 6)
    rows = (len(cuts) + cols - 1) // cols
    sheet = Image.new("RGB", (w * cols, h * rows))
    for k, c in enumerate(cuts):
        sheet.paste(c, ((k % cols) * w, (k // cols) * h))
    sheet.save(out)


if __name__ == "__main__":
    main()
