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


def wrapped_delta(a, b, size):
    """
    Shortest signed distance from b to a on a wrapping/toroidal axis.
    This makes stains wrap cleanly across texture edges.
    """
    delta = a - b

    if delta > size * 0.5:
        delta -= size
    elif delta < -size * 0.5:
        delta += size

    return delta


def value_noise_tileable(width, height, grid_size, rng):
    """
    Tileable value noise.

    The random grid wraps at the edges, so sampling near x=0 blends smoothly
    with sampling near x=width, and y=0 blends smoothly with y=height.
    """
    grid_width = max(2, math.ceil(width / grid_size))
    grid_height = max(2, math.ceil(height / grid_size))

    grid = []
    for _y in range(grid_height):
        row = []
        for _x in range(grid_width):
            row.append(rng.random())
        grid.append(row)

    values = [[0.0 for _x in range(width)] for _y in range(height)]

    for y in range(height):
        gy = (y / height) * grid_height
        y0 = int(math.floor(gy)) % grid_height
        y1 = (y0 + 1) % grid_height
        ty = smoothstep(gy - math.floor(gy))

        for x in range(width):
            gx = (x / width) * grid_width
            x0 = int(math.floor(gx)) % grid_width
            x1 = (x0 + 1) % grid_width
            tx = smoothstep(gx - math.floor(gx))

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


def box_blur_tileable(values, passes):
    """
    Small tileable blur. Useful for softening harsh pixel-level edge seams.
    """
    height = len(values)
    width = len(values[0])

    current = values

    for _ in range(passes):
        blurred = [[0.0 for _x in range(width)] for _y in range(height)]

        for y in range(height):
            ym = (y - 1) % height
            yp = (y + 1) % height

            for x in range(width):
                xm = (x - 1) % width
                xp = (x + 1) % width

                blurred[y][x] = (
                    current[ym][xm] + current[ym][x] + current[ym][xp] +
                    current[y][xm] + current[y][x] + current[y][xp] +
                    current[yp][xm] + current[yp][x] + current[yp][xp]
                ) / 9.0

        current = blurred

    return current


def blend_edges_for_extra_safety(values, blend_width):
    """
    Extra edge blending pass.

    The noise generation is already tileable, but this pass helps hide any
    remaining visible edge differences caused by random speckles/cracks.
    """
    height = len(values)
    width = len(values[0])

    if blend_width <= 0:
        return values

    blend_width = min(blend_width, width // 2, height // 2)

    result = [[values[y][x] for x in range(width)] for y in range(height)]

    for y in range(height):
        for i in range(blend_width):
            t = (i + 1) / (blend_width + 1)
            t = smoothstep(t)

            left_x = i
            right_x = width - 1 - i

            left_value = result[y][left_x]
            right_value = result[y][right_x]
            average = (left_value + right_value) * 0.5

            result[y][left_x] = lerp(average, left_value, t)
            result[y][right_x] = lerp(average, right_value, t)

    for x in range(width):
        for i in range(blend_width):
            t = (i + 1) / (blend_width + 1)
            t = smoothstep(t)

            top_y = i
            bottom_y = height - 1 - i

            top_value = result[top_y][x]
            bottom_value = result[bottom_y][x]
            average = (top_value + bottom_value) * 0.5

            result[top_y][x] = lerp(average, top_value, t)
            result[bottom_y][x] = lerp(average, bottom_value, t)

    return result


def add_wrapped_stains(height_map, rng, count):
    height = len(height_map)
    width = len(height_map[0])

    for _ in range(count):
        cx = rng.randrange(width)
        cy = rng.randrange(height)

        radius_x = rng.randint(max(8, width // 18), max(16, width // 3))
        radius_y = rng.randint(max(8, height // 18), max(16, height // 3))

        amount = rng.uniform(-0.08, 0.06)
        softness = rng.uniform(1.2, 4.0)

        for y in range(height):
            dy = wrapped_delta(y, cy, height) / radius_y

            for x in range(width):
                dx = wrapped_delta(x, cx, width) / radius_x
                distance = dx * dx + dy * dy
                mask = math.exp(-distance * softness)
                height_map[y][x] += mask * amount


def add_wrapped_cracks(height_map, rng, crack_count):
    height = len(height_map)
    width = len(height_map[0])

    for _ in range(crack_count):
        x = rng.uniform(0, width - 1)
        y = rng.uniform(0, height - 1)

        angle = rng.uniform(0.0, math.tau)
        length = rng.uniform(width * 0.12, width * 0.55)
        steps = max(8, int(length / 18.0))
        step_length = length / steps
        crack_width = rng.randint(1, 2)

        for _step in range(steps):
            angle += rng.uniform(-0.45, 0.45)

            x = (x + math.cos(angle) * step_length) % width
            y = (y + math.sin(angle) * step_length) % height

            ix = int(round(x)) % width
            iy = int(round(y)) % height

            for oy in range(-crack_width, crack_width + 1):
                for ox in range(-crack_width, crack_width + 1):
                    distance = math.sqrt(ox * ox + oy * oy)

                    if distance <= crack_width + 0.25:
                        px = (ix + ox) % width
                        py = (iy + oy) % height
                        height_map[py][px] -= rng.uniform(0.12, 0.24)

            # Occasional branch.
            if rng.random() < 0.13:
                branch_angle = angle + rng.choice([-1.0, 1.0]) * rng.uniform(0.55, 1.35)
                branch_length = rng.uniform(width * 0.02, width * 0.08)
                branch_steps = max(3, int(branch_length / 14.0))
                bx = x
                by = y

                for _branch_step in range(branch_steps):
                    branch_angle += rng.uniform(-0.55, 0.55)

                    bx = (bx + math.cos(branch_angle) * (branch_length / branch_steps)) % width
                    by = (by + math.sin(branch_angle) * (branch_length / branch_steps)) % height

                    ix = int(round(bx)) % width
                    iy = int(round(by)) % height

                    height_map[iy][ix] -= rng.uniform(0.10, 0.18)


def add_tileable_speckles(height_map, rng):
    """
    Adds grain/speckles, then relies on edge blending and tileable blur to avoid
    obvious hard seams at the texture borders.
    """
    height = len(height_map)
    width = len(height_map[0])

    for y in range(height):
        for x in range(width):
            height_map[y][x] += rng.gauss(0.0, 0.020)

            roll = rng.random()
            if roll > 0.986:
                height_map[y][x] -= rng.uniform(0.04, 0.12)
            elif roll < 0.007:
                height_map[y][x] += rng.uniform(0.03, 0.08)


def make_height_map(width, height, rng, stains, cracks, seam_blend):
    height_map = [[0.0 for _x in range(width)] for _y in range(height)]

    texture_scale = max(width, height) / 1024.0

    layers = [
        (int(256 * texture_scale), 0.32),
        (int(128 * texture_scale), 0.24),
        (int(64 * texture_scale), 0.18),
        (int(32 * texture_scale), 0.12),
        (int(16 * texture_scale), 0.08),
        (int(8 * texture_scale), 0.04),
        (int(4 * texture_scale), 0.02),
    ]

    total_weight = 0.0

    for grid_size, weight in layers:
        grid_size = max(2, min(grid_size, max(width, height)))
        layer = value_noise_tileable(width, height, grid_size, rng)
        add_noise_layer(height_map, layer, weight)
        total_weight += weight

    for y in range(height):
        for x in range(width):
            height_map[y][x] /= total_weight

    normalize(height_map)

    # Contrast curve.
    for y in range(height):
        for x in range(width):
            height_map[y][x] = pow(height_map[y][x], 1.12)

    add_wrapped_stains(height_map, rng, stains)
    add_tileable_speckles(height_map, rng)
    add_wrapped_cracks(height_map, rng, cracks)

    # A very light tileable blur helps prevent noisy one-pixel discontinuities.
    height_map = box_blur_tileable(height_map, passes=1)

    # Extra safety pass to make the visible border transition less obvious.
    height_map = blend_edges_for_extra_safety(height_map, seam_blend)

    for y in range(height):
        for x in range(width):
            height_map[y][x] = clamp(height_map[y][x], 0.0, 1.0)

    return height_map


def make_diffuse_pixels(height_map, rng):
    height = len(height_map)
    width = len(height_map[0])

    red_scale = rng.uniform(238.0, 256.0)
    green_scale = rng.uniform(235.0, 252.0)
    blue_scale = rng.uniform(225.0, 244.0)

    pixels = []

    for y in range(height):
        row = []

        for x in range(width):
            h = height_map[y][x]
            base = 0.38 + h * 0.34

            # Keep color noise smaller so it does not create obvious seam mismatch.
            base += rng.gauss(0.0, 0.010)
            base = clamp(base, 0.18, 0.88)

            r = base * red_scale
            g = base * green_scale
            b = base * blue_scale

            roll = rng.random()

            # Dark aggregate.
            if roll > 0.992:
                factor = rng.uniform(0.45, 0.75)
                r *= factor
                g *= factor
                b *= factor

            # Light aggregate.
            elif roll < 0.004:
                factor = rng.uniform(1.08, 1.25)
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


def blend_pixel_edges_for_extra_safety(pixels, blend_width):
    height = len(pixels)
    width = len(pixels[0])

    if blend_width <= 0:
        return pixels

    blend_width = min(blend_width, width // 2, height // 2)

    result = [[pixels[y][x] for x in range(width)] for y in range(height)]

    for y in range(height):
        for i in range(blend_width):
            t = smoothstep((i + 1) / (blend_width + 1))

            left_x = i
            right_x = width - 1 - i

            left = result[y][left_x]
            right = result[y][right_x]

            average = (
                int((left[0] + right[0]) * 0.5),
                int((left[1] + right[1]) * 0.5),
                int((left[2] + right[2]) * 0.5),
                255,
            )

            result[y][left_x] = (
                int(lerp(average[0], left[0], t)),
                int(lerp(average[1], left[1], t)),
                int(lerp(average[2], left[2], t)),
                255,
            )

            result[y][right_x] = (
                int(lerp(average[0], right[0], t)),
                int(lerp(average[1], right[1], t)),
                int(lerp(average[2], right[2], t)),
                255,
            )

    for x in range(width):
        for i in range(blend_width):
            t = smoothstep((i + 1) / (blend_width + 1))

            top_y = i
            bottom_y = height - 1 - i

            top = result[top_y][x]
            bottom = result[bottom_y][x]

            average = (
                int((top[0] + bottom[0]) * 0.5),
                int((top[1] + bottom[1]) * 0.5),
                int((top[2] + bottom[2]) * 0.5),
                255,
            )

            result[top_y][x] = (
                int(lerp(average[0], top[0], t)),
                int(lerp(average[1], top[1], t)),
                int(lerp(average[2], top[2], t)),
                255,
            )

            result[bottom_y][x] = (
                int(lerp(average[0], bottom[0], t)),
                int(lerp(average[1], bottom[1], t)),
                int(lerp(average[2], bottom[2], t)),
                255,
            )

    return result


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

    header[0] = 0
    header[1] = 0
    header[2] = 2

    header[3:8] = b"\x00\x00\x00\x00\x00"

    header[8:10] = (0).to_bytes(2, "little")
    header[10:12] = (0).to_bytes(2, "little")
    header[12:14] = width.to_bytes(2, "little")
    header[14:16] = height.to_bytes(2, "little")
    header[16] = 32
    header[17] = 8

    with open(path, "wb") as file:
        file.write(header)

        # Bottom-to-top row order.
        for y in range(height - 1, -1, -1):
            row = pixels[y]

            for x in range(width):
                r, g, b, a = row[x]

                # TGA truecolor storage is BGRA for 32-bit files.
                file.write(bytes((b, g, r, a)))


def generate(width, height, seed, stains, cracks, normal_strength, invert_y, seam_blend):
    if seed is None:
        seed = random.randint(0, 2**32 - 1)

    rng = random.Random(seed)

    height_map = make_height_map(
        width=width,
        height=height,
        rng=rng,
        stains=stains,
        cracks=cracks,
        seam_blend=seam_blend,
    )

    diffuse_pixels = make_diffuse_pixels(height_map, rng)
    diffuse_pixels = blend_pixel_edges_for_extra_safety(diffuse_pixels, seam_blend)

    # Normal is generated after the tileable height map is finalized.
    normal_pixels = make_normal_pixels(height_map, normal_strength, invert_y)

    return diffuse_pixels, normal_pixels, seed


def main():
    parser = argparse.ArgumentParser(
        description="Generate tileable, engine-compatible concrete diffuse.tga and normal.tga textures."
    )

    parser.add_argument("--out-dir", default=".", help="Output directory.")
    parser.add_argument("--width", type=int, default=3072, help="Texture width.")
    parser.add_argument("--height", type=int, default=3072, help="Texture height.")
    parser.add_argument("--seed", type=int, default=None, help="Random seed for repeatable output.")
    parser.add_argument("--stains", type=int, default=17, help="Number of stains/discoloration patches.")
    parser.add_argument("--cracks", type=int, default=9, help="Number of random cracks.")
    parser.add_argument("--normal-strength", type=float, default=4.0, help="Normal map strength.")
    parser.add_argument(
        "--seam-blend",
        type=int,
        default=192,
        help="Number of pixels near each texture edge to softly blend for better tiling.",
    )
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
        seam_blend=args.seam_blend,
    )

    diffuse_path = out_dir / "diffuse.tga"
    normal_path = out_dir / "normal.tga"

    write_engine_tga(diffuse_path, args.width, args.height, diffuse_pixels)
    write_engine_tga(normal_path, args.width, args.height, normal_pixels)

    print(f"Generated: {diffuse_path}")
    print(f"Generated: {normal_path}")
    print(f"Seed: {seed}")
    print("Format: 32-bit uncompressed BGRA TGA, bottom-to-top, no color map")
    print("Tiling: tileable noise, wrapped stains/cracks, wrapped normal sampling")


if __name__ == "__main__":
    main()