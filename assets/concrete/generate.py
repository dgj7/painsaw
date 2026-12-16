import argparse
import math
import random
from pathlib import Path


def clamp(value, minimum, maximum):
    return max(minimum, min(maximum, value))


def lerp(a, b, t):
    return a + (b - a) * t


def smoothstep(t):
    return t * t * (3.0 - 2.0 * t)


def value_noise(width, height, grid_size, rng):
    grid_width = width // grid_size + 3
    grid_height = height // grid_size + 3

    grid = []
    for _y in range(grid_height):
        row = []
        for _x in range(grid_width):
            row.append(rng.random())
        grid.append(row)

    values = [[0.0 for _x in range(width)] for _y in range(height)]

    for y in range(height):
        gy = y / grid_size
        y0 = int(gy)
        y1 = y0 + 1
        ty = smoothstep(gy - y0)

        for x in range(width):
            gx = x / grid_size
            x0 = int(gx)
            x1 = x0 + 1
            tx = smoothstep(gx - x0)

            a = grid[y0][x0]
            b = grid[y0][x1]
            c = grid[y1][x0]
            d = grid[y1][x1]

            top = lerp(a, b, tx)
            bottom = lerp(c, d, tx)

            values[y][x] = lerp(top, bottom, ty)

    return values


def add_noise_layer(target, layer, weight):
    height = len(target)
    width = len(target[0])

    for y in range(height):
        target_row = target[y]
        layer_row = layer[y]

        for x in range(width):
            target_row[x] += layer_row[x] * weight


def normalize(values):
    height = len(values)
    width = len(values[0])

    low = values[0][0]
    high = values[0][0]

    for y in range(height):
        for x in range(width):
            value = values[y][x]
            low = min(low, value)
            high = max(high, value)

    span = max(0.000001, high - low)

    for y in range(height):
        for x in range(width):
            values[y][x] = (values[y][x] - low) / span


def make_height_map(width, height, rng, stains, cracks):
    height_map = [[0.0 for _x in range(width)] for _y in range(height)]

    layers = [
        (256, 0.32),
        (128, 0.24),
        (64, 0.18),
        (32, 0.12),
        (16, 0.08),
        (8, 0.04),
        (4, 0.02),
    ]

    total_weight = 0.0

    for grid_size, weight in layers:
        grid_size = max(2, min(grid_size, max(width, height)))
        layer = value_noise(width, height, grid_size, rng)
        add_noise_layer(height_map, layer, weight)
        total_weight += weight

    for y in range(height):
        for x in range(width):
            height_map[y][x] /= total_weight

    normalize(height_map)

    # Contrast curve.
    for y in range(height):
        for x in range(width):
            height_map[y][x] = pow(height_map[y][x], 1.15)

    # Large soft stains.
    for _ in range(stains):
        cx = rng.randrange(width)
        cy = rng.randrange(height)

        radius_x = rng.randint(max(8, width // 18), max(16, width // 3))
        radius_y = rng.randint(max(8, height // 18), max(16, height // 3))

        amount = rng.uniform(-0.09, 0.07)
        softness = rng.uniform(1.2, 4.0)

        for y in range(height):
            dy = (y - cy) / radius_y

            for x in range(width):
                dx = (x - cx) / radius_x
                distance = dx * dx + dy * dy
                mask = math.exp(-distance * softness)
                height_map[y][x] += mask * amount

    # Fine concrete grain and aggregate speckles.
    for y in range(height):
        for x in range(width):
            height_map[y][x] += rng.gauss(0.0, 0.026)

            roll = rng.random()
            if roll > 0.982:
                height_map[y][x] -= rng.uniform(0.05, 0.16)
            elif roll < 0.009:
                height_map[y][x] += rng.uniform(0.03, 0.09)

    # Recessed cracks.
    for _ in range(cracks):
        x = rng.uniform(0, width - 1)
        y = rng.uniform(0, height - 1)
        angle = rng.uniform(0.0, math.tau)
        length = rng.uniform(width * 0.15, width * 0.75)
        steps = max(8, int(length / 18.0))
        step_length = length / steps
        crack_width = rng.randint(1, 2)

        for _step in range(steps):
            angle += rng.uniform(-0.45, 0.45)
            x += math.cos(angle) * step_length
            y += math.sin(angle) * step_length

            ix = int(round(x))
            iy = int(round(y))

            for oy in range(-crack_width, crack_width + 1):
                for ox in range(-crack_width, crack_width + 1):
                    px = ix + ox
                    py = iy + oy

                    if 0 <= px < width and 0 <= py < height:
                        distance = math.sqrt(ox * ox + oy * oy)
                        if distance <= crack_width + 0.25:
                            height_map[py][px] -= rng.uniform(0.16, 0.30)

            # Occasional branch.
            if rng.random() < 0.16:
                branch_angle = angle + rng.choice([-1.0, 1.0]) * rng.uniform(0.55, 1.35)
                branch_length = rng.uniform(width * 0.025, width * 0.10)
                branch_steps = max(3, int(branch_length / 14.0))
                bx = x
                by = y

                for _branch_step in range(branch_steps):
                    branch_angle += rng.uniform(-0.55, 0.55)
                    bx += math.cos(branch_angle) * (branch_length / branch_steps)
                    by += math.sin(branch_angle) * (branch_length / branch_steps)

                    ix = int(round(bx))
                    iy = int(round(by))

                    if 0 <= ix < width and 0 <= iy < height:
                        height_map[iy][ix] -= rng.uniform(0.12, 0.22)

    for y in range(height):
        for x in range(width):
            height_map[y][x] = clamp(height_map[y][x], 0.0, 1.0)

    return height_map


def make_diffuse_pixels(height_map, rng):
    height = len(height_map)
    width = len(height_map[0])

    red_scale = rng.uniform(238.0, 258.0)
    green_scale = rng.uniform(235.0, 252.0)
    blue_scale = rng.uniform(225.0, 244.0)

    pixels = []

    for y in range(height):
        row = []

        for x in range(width):
            h = height_map[y][x]
            base = 0.38 + h * 0.34
            base += rng.gauss(0.0, 0.018)
            base = clamp(base, 0.18, 0.88)

            r = base * red_scale
            g = base * green_scale
            b = base * blue_scale

            roll = rng.random()

            # Dark aggregate.
            if roll > 0.988:
                factor = rng.uniform(0.35, 0.70)
                r *= factor
                g *= factor
                b *= factor

            # Light aggregate.
            elif roll < 0.006:
                factor = rng.uniform(1.10, 1.35)
                r *= factor
                g *= factor
                b *= factor

            row.append((
                int(clamp(r, 0, 255)),
                int(clamp(g, 0, 255)),
                int(clamp(b, 0, 255)),
                255,
            ))

        pixels.append(row)

    return pixels


def sample_height(height_map, x, y):
    height = len(height_map)
    width = len(height_map[0])

    x = x % width
    y = y % height

    return height_map[y][x]


def make_normal_pixels(height_map, strength, invert_y):
    height = len(height_map)
    width = len(height_map[0])

    pixels = []

    for y in range(height):
        row = []

        for x in range(width):
            left = sample_height(height_map, x - 1, y)
            right = sample_height(height_map, x + 1, y)
            up = sample_height(height_map, x, y - 1)
            down = sample_height(height_map, x, y + 1)

            dx = right - left
            dy = down - up

            nx = -dx * strength
            ny = -dy * strength
            nz = 1.0

            length = math.sqrt(nx * nx + ny * ny + nz * nz)
            nx /= length
            ny /= length
            nz /= length

            r = int(clamp((nx * 0.5 + 0.5) * 255.0, 0, 255))
            g = int(clamp((ny * 0.5 + 0.5) * 255.0, 0, 255))
            b = int(clamp((nz * 0.5 + 0.5) * 255.0, 0, 255))

            if invert_y:
                g = 255 - g

            row.append((r, g, b, 255))

        pixels.append(row)

    return pixels


def write_engine_tga(path, width, height, pixels):
    """
    Writes the exact TGA subset currently supported by the engine:

    - no image ID
    - no color map
    - image type 2: uncompressed truecolor
    - 32 bits per pixel
    - BGRA byte order
    - bottom-to-top rows
    - left-to-right pixels
    - no TGA footer
    """
    if width > 65535 or height > 65535:
        raise ValueError("TGA width/height must fit in 16 bits")

    header = bytearray(18)

    header[0] = 0                  # ID length
    header[1] = 0                  # no color map
    header[2] = 2                  # uncompressed truecolor

    header[3:8] = b"\x00\x00\x00\x00\x00"

    header[8:10] = (0).to_bytes(2, "little")       # x origin
    header[10:12] = (0).to_bytes(2, "little")      # y origin
    header[12:14] = width.to_bytes(2, "little")
    header[14:16] = height.to_bytes(2, "little")
    header[16] = 32                 # pixel depth
    header[17] = 8                  # 8 alpha bits, bottom-to-top, left-to-right

    with open(path, "wb") as file:
        file.write(header)

        # Engine currently parses bottom-to-top TGA by reversing rows.
        # Therefore write rows bottom-to-top.
        for y in range(height - 1, -1, -1):
            row = pixels[y]

            for x in range(width):
                r, g, b, a = row[x]

                # TGA truecolor storage is BGRA for 32-bit files.
                file.write(bytes((b, g, r, a)))


def generate(width, height, seed, stains, cracks, normal_strength, invert_y):
    if seed is None:
        seed = random.randint(0, 2**32 - 1)

    rng = random.Random(seed)

    height_map = make_height_map(width, height, rng, stains, cracks)
    diffuse_pixels = make_diffuse_pixels(height_map, rng)
    normal_pixels = make_normal_pixels(height_map, normal_strength, invert_y)

    return diffuse_pixels, normal_pixels, seed


def main():
    parser = argparse.ArgumentParser(
        description="Generate engine-compatible concrete diffuse.tga and normal.tga textures."
    )

    parser.add_argument("--out-dir", default=".", help="Output directory.")
    parser.add_argument("--width", type=int, default=1024, help="Texture width.")
    parser.add_argument("--height", type=int, default=1024, help="Texture height.")
    parser.add_argument("--seed", type=int, default=None, help="Random seed for repeatable output.")
    parser.add_argument("--stains", type=int, default=8, help="Number of stains/discoloration patches.")
    parser.add_argument("--cracks", type=int, default=4, help="Number of random cracks.")
    parser.add_argument("--normal-strength", type=float, default=4.0, help="Normal map strength.")
    parser.add_argument(
        "--invert-y",
        action="store_true",
        help="Invert green channel of the normal map.",
    )

    args = parser.parse_args()

    if args.width <= 0 or args.height <= 0:
        raise ValueError("width and height must be positive")

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    diffuse_pixels, normal_pixels, seed = generate(
        width=args.width,
        height=args.height,
        seed=args.seed,
        stains=args.stains,
        cracks=args.cracks,
        normal_strength=args.normal_strength,
        invert_y=args.invert_y,
    )

    diffuse_path = out_dir / "diffuse.tga"
    normal_path = out_dir / "normal.tga"

    write_engine_tga(diffuse_path, args.width, args.height, diffuse_pixels)
    write_engine_tga(normal_path, args.width, args.height, normal_pixels)

    print(f"Generated: {diffuse_path}")
    print(f"Generated: {normal_path}")
    print(f"Seed: {seed}")
    print("Format: 32-bit uncompressed BGRA TGA, bottom-to-top, no color map")


if __name__ == "__main__":
    main()