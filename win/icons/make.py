#!/usr/bin/env python3
"""Vẽ các biểu tượng Dấu Key ra SVG rồi đóng thành .ico. Cần rsvg-convert và Pillow."""
import io, struct, subprocess, sys
from pathlib import Path
from PIL import Image

HERE = Path(__file__).parent
RED = ("#ff5a4d", "#d81e2c", "#8f0f1c")
BLUE = ("#5b8def", "#2f5fd0", "#1b3a86")
GOLD = "#ffd23f"

def line(pts, width, color="#fff"):
    d = "M" + "L".join(f"{x} {y}" for x, y in pts)
    return (f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{width}" '
            'stroke-linecap="round" stroke-linejoin="round"/>')

def key(colors, glyph, small):
    """Phím bàn phím 64x64. Cỡ nhỏ bỏ viền nổi để chữ được to."""
    a, b, c = colors
    grad = f'<linearGradient id="g" x2="0" y2="1"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'
    if small:
        body = f'<rect width="64" height="64" rx="14" fill="{c}"/><rect width="64" height="58" rx="14" fill="url(#g)"/>'
    else:
        body = (f'<rect x="2" y="3" width="60" height="59" rx="14" fill="{c}"/>'
                f'<rect x="2" y="2" width="60" height="53" rx="14" fill="url(#g)"/>'
                '<path d="M16 5.5H48" stroke="#fff" stroke-opacity=".45" stroke-width="2" stroke-linecap="round"/>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs>{grad}</defs>{body}{glyph}</svg>'

def app(small):
    # Chữ "ấ": thân trắng, dấu vàng.
    if small:
        g = '<circle cx="29" cy="39" r="11" fill="none" stroke="#fff" stroke-width="7"/>' + line([(41, 28), (41, 50)], 7)
        g += line([(18, 20), (28, 11), (38, 20)], 6, GOLD) + line([(46, 14), (53, 7)], 6, GOLD)
    else:
        g = '<circle cx="29" cy="37" r="9.5" fill="none" stroke="#fff" stroke-width="5.5"/>' + line([(39.5, 27.5), (39.5, 46.5)], 5.5)
        g += line([(20.5, 20.5), (29, 13), (37.5, 20.5)], 4.6, GOLD) + line([(43, 16), (48.5, 9.5)], 4.6, GOLD)
    return key(RED, g, small)

def viet(small):
    if small:
        g = line([(12, 22), (26, 47), (40, 22)], 8.5) + line([(48, 15), (55, 7)], 7, GOLD)
    else:
        g = line([(15, 22), (27.5, 45), (40, 22)], 7) + line([(46.5, 17), (53, 9.5)], 5.5, GOLD)
    return key(RED, g, small)

def eng(small):
    if small:
        g = line([(44, 13), (21, 13), (21, 46), (44, 46)], 8.5) + line([(21, 29.5), (40, 29.5)], 8.5)
    else:
        g = line([(42, 14), (23, 14), (23, 44), (42, 44)], 6.5) + line([(23, 29), (39, 29)], 6.5)
    return key(BLUE, g, small)

def render(draw, size):
    png = subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size)],
                         input=draw(size <= 24).encode(), capture_output=True, check=True).stdout
    return Image.open(io.BytesIO(png)).convert("RGBA")

def bmp(im):
    n = im.width
    head = struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    px = im.transpose(Image.FLIP_TOP_BOTTOM).tobytes("raw", "BGRA")
    return head + px + bytes(((n + 31) // 32) * 4 * n)

def ico(path, draw, sizes):
    data = []
    for s in sizes:
        im = render(draw, s)
        if s >= 256:
            b = io.BytesIO(); im.save(b, "PNG", optimize=True)  # Windows chỉ nhận PNG 32 bit trong .ico
            data.append(b.getvalue())
        else:
            data.append(bmp(im))
    out, off = struct.pack("<HHH", 0, 1, len(sizes)), 6 + 16 * len(sizes)
    for s, d in zip(sizes, data):
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(d), off); off += len(d)
    path.write_bytes(out + b"".join(data))
    print(path.name, path.stat().st_size)

for name, draw, sizes in [("app", app, (16, 24, 32, 48, 256)), ("viet", viet, (16, 20, 24, 32)), ("eng", eng, (16, 20, 24, 32))]:
    ico(HERE / f"{name}.ico", draw, sizes)
    (HERE / f"{name}.svg").write_text(draw(False))
if len(sys.argv) > 1:  # bảng xem trước
    sheet = Image.new("RGB", (900, 620), "#f3f3f3"); sheet.paste("#202020", (450, 0, 900, 620))
    for half in (0, 450):
        for r, d in enumerate((app, viet, eng)):
            x = half + 10
            for s in (128, 48, 32, 24, 16):
                i = render(d, s); sheet.paste(i, (x, 10 + r * 140), i); x += s + 12
            i = render(d, 16).resize((112, 112), Image.NEAREST); sheet.paste(i, (x, 10 + r * 140), i)
    sheet.save(sys.argv[1])
