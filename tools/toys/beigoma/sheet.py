"""Tiles a check's shots into one small contact sheet, to look at a plan's moments side by side.

python3 tools/toys/beigoma/sheet.py <out.png> <shot.png>... [--scale 0.5]
"""

import sys

from PIL import Image


def main() -> None:
    args = sys.argv[1:]
    scale = 0.5
    if "--scale" in args:
        i = args.index("--scale")
        scale = float(args[i + 1])
        del args[i : i + 2]
    out, files = args[0], args[1:]
    ims = [Image.open(f).convert("RGB") for f in files]
    w, h = int(ims[0].width * scale), int(ims[0].height * scale)
    sheet = Image.new("RGB", (w * len(ims), h))
    for k, im in enumerate(ims):
        sheet.paste(im.resize((w, h)), (k * w, 0))
    sheet.save(out)


if __name__ == "__main__":
    main()
