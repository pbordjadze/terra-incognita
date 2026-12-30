#!/usr/bin/env python3
"""Two stills side by side, each labelled above, for a critic.

    python3 tools/toys/sunstone/pair.py <left.png> <right.png> <out.png> "<left label>" "<right label>"

For example idle.json's landfall (untouched) beside start.json's (played), each from
`sunstone-check play <plan> <out-dir>`.
"""

import sys

from PIL import Image, ImageDraw, ImageFont

BAR = 70
GAP = 12
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def main() -> None:
    left, right, out, left_label, right_label = sys.argv[1:6]
    a = Image.open(left).convert("RGB")
    b = Image.open(right).convert("RGB")
    sheet = Image.new("RGB", (a.width + GAP + b.width, max(a.height, b.height) + BAR), "white")
    sheet.paste(a, (0, BAR))
    sheet.paste(b, (a.width + GAP, BAR))
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.truetype(FONT, 30)
    draw.text((20, 18), left_label, fill="black", font=font)
    draw.text((a.width + GAP + 20, 18), right_label, fill="black", font=font)
    sheet.save(out)


if __name__ == "__main__":
    main()
