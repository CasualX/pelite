"""Write the sample's icon, cursor, and bitmap resources using only Python."""

import struct
import zlib
from pathlib import Path


TRANSPARENT = (0, 0, 0, 0)
NAVY = (29, 46, 63, 255)
TEAL = (21, 141, 132, 255)
MINT = (126, 226, 180, 255)
PAPER = (237, 250, 245, 255)


def report_icon(x, y):
    if not (2 <= x < 14 and 1 <= y < 15) or x - y > 9:
        return TRANSPARENT
    if x in (2, 13) or y in (1, 14) or x - y == 9:
        return NAVY
    if x >= 10 and y <= 5:
        return MINT
    if y in (7, 9, 11) and 5 <= x <= (9 if y == 11 else 10):
        return TEAL
    return PAPER


def report_cursor(x, y):
    if not (2 <= x <= 18 and 2 <= y <= 23 and x <= y and y <= 2 * x + 11):
        return TRANSPARENT
    if x == 2 or x == y or y == 2 * x + 11 or (y == 23 and x < 12) or (x >= 10 and y == 18):
        return NAVY
    if y > 18 and x >= 12:
        return TRANSPARENT
    return MINT


def dib_header(width, height, bits_per_pixel, size):
    return struct.pack("<IiiHHIIiiII", 40, width, height, 1, bits_per_pixel, 0, size, 0, 0, 0, 0)


def icon_dib(size, pixel):
    color = bytearray()
    mask = bytearray()
    for y in reversed(range(size)):
        row_mask = bytearray((size + 31) // 32 * 4)
        for x in range(size):
            r, g, b, a = pixel(x, y)
            color.extend((b, g, r, a))
            if not a:
                row_mask[x // 8] |= 0x80 >> (x % 8)
        mask.extend(row_mask)
    return dib_header(size, size * 2, 32, len(color) + len(mask)) + color + mask


def png_chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def icon_png(size, pixel):
    scanlines = bytearray()
    for y in range(size):
        scanlines.append(0)
        for x in range(size):
            scanlines.extend(pixel(x, y))
    return b"\x89PNG\r\n\x1a\n" + b"".join((
        png_chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)),
        png_chunk(b"IDAT", zlib.compress(scanlines, level=9)),
        png_chunk(b"IEND", b""),
    ))


def write_image_group(filename, kind, images):
    directory = bytearray(struct.pack("<HHH", 0, kind, len(images)))
    payload = bytearray()
    for size, first, second, data in images:
        offset = 6 + 16 * len(images) + len(payload)
        directory.extend(struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, first, second, len(data), offset))
        payload.extend(data)
    Path(filename).write_bytes(directory + payload)


def write_color_bitmap():
    width, height = 96, 12
    colors = (NAVY, TEAL, MINT, PAPER)
    pixels = bytearray()
    for _ in range(height):
        for x in range(width):
            r, g, b, _ = colors[x // (width // len(colors))]
            pixels.extend((b, g, r))
        pixels.extend(bytes(-width * 3 % 4))
    header = dib_header(width, height, 24, len(pixels))
    bitmap = struct.pack("<2sIHHI", b"BM", 14 + len(header) + len(pixels), 0, 0, 14 + len(header))
    Path("colors.bmp").write_bytes(bitmap + header + pixels)


if __name__ == "__main__":
    write_image_group("report.ico", 1, [
        (16, 1, 32, icon_dib(16, report_icon)),
        (32, 1, 32, icon_dib(32, lambda x, y: report_icon(x // 2, y // 2))),
        (64, 1, 32, icon_png(64, lambda x, y: report_icon(x // 4, y // 4))),
    ])
    write_image_group("report.cur", 2, [(32, 2, 2, icon_dib(32, report_cursor))])
    write_color_bitmap()
