from pathlib import Path
import random

width = 16
height = 16

# TGA header: uncompressed true-color image, 32-bit BGRA.
# Bottom-left origin, left-to-right.
header = bytearray(18)
header[0] = 0          # ID length
header[1] = 0          # no color map
header[2] = 2          # uncompressed true-color image
header[12] = width & 0xff
header[13] = (width >> 8) & 0xff
header[14] = height & 0xff
header[15] = (height >> 8) & 0xff
header[16] = 32        # bits per pixel
header[17] = 8         # 8 alpha bits, bottom-left origin, left-to-right

stone_light = (226, 190, 105, 255)
stone_mid = (196, 151, 75, 255)
stone_dark = (135, 95, 48, 255)
mortar = (102, 74, 39, 255)
capstone = (242, 210, 130, 255)

image = []

for y in range(height):
    row = []

    for x in range(width):
        # Slight left-to-right shading so the pyramid has a sunlit side and shadow side.
        if x < width * 0.45:
            base = stone_light
        elif x < width * 0.70:
            base = stone_mid
        else:
            base = stone_dark

        r, g, b, a = base

        # Add deterministic stone noise.
        noise = ((x * 17 + y * 31 + x * y * 7) % 21) - 10
        r = max(0, min(255, r + noise))
        g = max(0, min(255, g + noise))
        b = max(0, min(255, b + noise))

        color = (r, g, b, a)

        # Horizontal block rows.
        if y in (3, 6, 9, 12):
            color = mortar

        # Staggered vertical joints.
        row_height = y // 3
        joint_offset = 0 if row_height % 2 == 0 else 2
        if (x + joint_offset) % 5 == 0 and y not in (3, 6, 9, 12):
            color = tuple(max(0, c - 45) if i < 3 else c for i, c in enumerate(color))

        # Lighter cap/top stones. These will show near the apex on side faces.
        if y >= 13 and 6 <= x <= 10:
            color = capstone

        # A few darker cracks.
        if (x, y) in {
            (2, 2), (3, 2), (8, 4), (9, 4),
            (12, 7), (13, 7), (5, 11), (6, 11),
        }:
            color = mortar

        row.append(color)

    image.append(row)

pixels = bytearray()

# Bottom-left origin TGA stores rows bottom-to-top.
for row in reversed(image):
    for red, green, blue, alpha in row:
        # TGA 32-bit true-color stores BGRA.
        pixels.extend([blue, green, red, alpha])

Path("pyramid.tga").write_bytes(header + pixels)

print("wrote pyramid.tga")
print(f"bytes: {len(header) + len(pixels)}")