#!/usr/bin/env python3
"""Overlay launcher icon + app label onto a dx-generated Android res dir.

dx regenerates the gradle project (and its template res) on every build,
overwriting any direct edits. Run this AFTER `dx build --platform android`
and BEFORE `./gradlew assembleDebug` so the packaged APK carries our icon.
"""
import os, sys
from PIL import Image, ImageDraw

res = sys.argv[1]
name = sys.argv[2] if len(sys.argv) > 2 else "Embedded Learner"
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))  # dioxus-app/
src = Image.open(os.path.join(root, "assets", "icon.png")).convert("RGBA")

# legacy launcher icons (full + round variants)
for dpi, s in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)]:
    img = src.resize((s, s), Image.LANCZOS)
    img.save(f"{res}/mipmap-{dpi}/ic_launcher.webp", "WEBP", quality=90)
    m = Image.new("L", (s * 4, s * 4), 0)
    ImageDraw.Draw(m).ellipse([0, 0, s * 4 - 1, s * 4 - 1], fill=255)
    r = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    r.paste(img, (0, 0), m.resize((s, s), Image.LANCZOS))
    r.save(f"{res}/mipmap-{dpi}/ic_launcher_round.webp", "WEBP", quality=90)

# adaptive icon: chip glyph over solid slate background
os.makedirs(f"{res}/drawable-nodpi", exist_ok=True)
fg = Image.new("RGBA", (432, 432), (0, 0, 0, 0))
glyph = src.resize((236, 236), Image.LANCZOS)
fg.paste(glyph, (98, 98), glyph)
fg.save(f"{res}/drawable-nodpi/ic_launcher_foreground.png")

for old in [f"{res}/drawable/ic_launcher_background.xml",
            f"{res}/drawable-v24/ic_launcher_foreground.xml"]:
    if os.path.exists(old):
        os.remove(old)
with open(f"{res}/values/ic_launcher_colors.xml", "w") as f:
    f.write('<?xml version="1.0" encoding="utf-8"?>\n<resources>\n'
            '    <color name="ic_launcher_bg">#111827</color>\n</resources>\n')
open(f"{res}/mipmap-anydpi-v26/ic_launcher.xml", "w").write(
    '<?xml version="1.0" encoding="utf-8"?>\n'
    '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
    '    <background android:drawable="@color/ic_launcher_bg" />\n'
    '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
    '</adaptive-icon>\n')

p = f"{res}/values/strings.xml"
s = open(p).read().replace("<string name=\"app_name\">DioxusApp</string>",
                           f"<string name=\"app_name\">{name}</string>")
open(p, "w").write(s)
print(f"overlay applied: {res} (label: {name})")
