#!/usr/bin/env python3
"""Generate Madify launcher icons from the upstream Madify icon.

Outputs:
  res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/ic_launcher.png  (legacy, API 24+)
  res/mipmap-anydpi-v26/ic_launcher.xml                        (adaptive, API 26+)
  res/drawable/ic_launcher_fg.png                              (adaptive foreground)
"""
import os
import sys
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.environ.get("MADIFY_ICON_SRC", "/home/z/my-project/work/Madify/images/icon.png")
RES = os.path.join(ROOT, "res")

DENSITIES = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}


def main():
    img = Image.open(SRC).convert("RGBA")
    side = min(img.size)
    img = img.crop(((img.width - side) // 2, (img.height - side) // 2,
                    (img.width + side) // 2, (img.height + side) // 2))

    # Legacy launcher icons
    for dpi, size in DENSITIES.items():
        d = os.path.join(RES, f"mipmap-{dpi}")
        os.makedirs(d, exist_ok=True)
        img.resize((size, size), Image.LANCZOS).save(os.path.join(d, "ic_launcher.png"))

    # Adaptive foreground: 108dp canvas (432px), icon inside 66% safe zone
    canvas = Image.new("RGBA", (432, 432), (0, 0, 0, 0))
    fg_size = int(432 * 0.66)
    fg = img.resize((fg_size, fg_size), Image.LANCZOS)
    off = (432 - fg_size) // 2
    canvas.paste(fg, (off, off), fg)
    d = os.path.join(RES, "drawable")
    os.makedirs(d, exist_ok=True)
    canvas.save(os.path.join(d, "ic_launcher_fg.png"))

    # Sample background color from icon corner
    px = img.resize((16, 16)).getpixel((2, 2))
    bg_hex = "#FF{:02X}{:02X}{:02X}".format(px[0], px[1], px[2])

    anydpi = os.path.join(RES, "mipmap-anydpi-v26")
    os.makedirs(anydpi, exist_ok=True)
    with open(os.path.join(anydpi, "ic_launcher.xml"), "w") as f:
        f.write(
            '<?xml version="1.0" encoding="utf-8"?>\n'
            '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
            '    <background android:drawable="@color/launcher_bg"/>\n'
            '    <foreground android:drawable="@drawable/ic_launcher_fg"/>\n'
            "</adaptive-icon>\n"
        )

    print("icons generated, sampled bg:", bg_hex)


if __name__ == "__main__":
    sys.exit(main())
