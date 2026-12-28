"""Generate Mouseloom's application icon (needs Pillow; not needed to build).

Usage:
    python scripts/make_icon.py

A deliberately quiet mark for the small places it lives: a deep-teal tile with
one upright cream mouse, a dark wheel slot, one teal wheel and one teal side
button. No orbit rings, sparkles, gradients-over-details or extra accents.

Writes:
    crates/mouseloom-app/assets/mouseloom.ico
    crates/mouseloom-app/assets/mouseloom-icon.png
    docs/assets/icon-256.png
    docs/assets/icon-montage.png
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates" / "mouseloom-app" / "assets"
DOCS = ROOT / "docs" / "assets"
SIZE = 1024

INK = "#10251D"
FOREST_TOP = (27, 67, 53)
FOREST_BOTTOM = (16, 37, 29)
TEAL = "#58C7BB"
CREAM = "#F4F0E3"
CREAM_LIGHT = "#FCFAF3"


def lerp(a: int, b: int, t: float) -> int:
    return round(a + (b - a) * t)


def vertical_gradient(top: tuple[int, int, int], bottom: tuple[int, int, int]) -> Image.Image:
    image = Image.new("RGBA", (SIZE, SIZE))
    pixels = image.load()
    for y in range(SIZE):
        t = y / (SIZE - 1)
        color = tuple(lerp(top[i], bottom[i], t) for i in range(3)) + (255,)
        for x in range(SIZE):
            pixels[x, y] = color
    return image


def make_icon() -> Image.Image:
    # One rounded tile. A gentle vertical tint is the only background detail.
    canvas = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    tile_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(tile_mask).rounded_rectangle((28, 28, 996, 996), radius=240, fill=255)
    canvas.paste(vertical_gradient(FOREST_TOP, FOREST_BOTTOM), (0, 0), tile_mask)

    # A soft contact shadow keeps the mouse grounded without drawing an outline.
    body_box = (346, 174, 678, 850)
    shadow_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shadow_mask).rounded_rectangle(
        (body_box[0], body_box[1] + 28, body_box[2], body_box[3] + 28),
        radius=166,
        fill=120,
    )
    shadow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shadow.putalpha(shadow_mask.filter(ImageFilter.GaussianBlur(34)))
    shadow.putalpha(ImageChops.multiply(shadow.getchannel("A"), tile_mask))
    canvas.alpha_composite(shadow)

    # Upright cream mouse, large enough to read at 16px.
    mouse = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    md = ImageDraw.Draw(mouse)
    md.rounded_rectangle(body_box, radius=166, fill=CREAM)
    body_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(body_mask).rounded_rectangle(body_box, radius=166, fill=255)

    shell = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    ImageDraw.Draw(shell).rectangle((0, 0, SIZE, 446), fill=CREAM_LIGHT)
    shell.putalpha(ImageChops.multiply(shell.getchannel("A"), body_mask))
    mouse.alpha_composite(shell)
    md = ImageDraw.Draw(mouse)

    # Click-shell seam: a single dark line, clipped to the body.
    seam = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    seam_alpha = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(seam_alpha).rectangle((0, 440, SIZE, 456), fill=255)
    seam.putalpha(ImageChops.multiply(seam_alpha, body_mask))
    mouse.alpha_composite(seam)
    md = ImageDraw.Draw(mouse)

    # The wheel is the one high-contrast detail: ink slot, teal scroll pill.
    md.rounded_rectangle((468, 244, 556, 438), radius=44, fill=INK)
    md.rounded_rectangle((492, 272, 532, 360), radius=20, fill=TEAL)

    # One side button, framed by the same ink so it reads separately from the body.
    md.rounded_rectangle((650, 462, 760, 606), radius=48, fill=INK)
    md.rounded_rectangle((662, 474, 748, 594), radius=38, fill=TEAL)

    canvas.alpha_composite(mouse)
    clipped = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    clipped.paste(canvas, (0, 0), tile_mask)
    return clipped


def montage(master: Image.Image) -> Image.Image:
    """Show how the icon reads at the sizes Windows actually uses."""
    sizes = [16, 24, 32, 48, 64, 128, 256]
    canvas = Image.new("RGBA", (1180, 328), (244, 240, 227, 255))
    x = 24
    for size in sizes:
        image = master.resize((size, size), Image.Resampling.LANCZOS)
        shown = image
        if size <= 32:
            shown = image.resize((size * 4, size * 4), Image.Resampling.NEAREST)
        elif size <= 64:
            shown = image.resize((size * 2, size * 2), Image.Resampling.NEAREST)
        y = 22 + (284 - shown.height) // 2
        canvas.alpha_composite(shown, (x, y))
        x += shown.width + 20
    return canvas


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    DOCS.mkdir(parents=True, exist_ok=True)
    master = make_icon()

    icon_sizes = [
        (256, 256),
        (128, 128),
        (96, 96),
        (64, 64),
        (48, 48),
        (40, 40),
        (32, 32),
        (24, 24),
        (20, 20),
        (16, 16),
    ]
    master.save(ASSETS / "mouseloom.ico", format="ICO", sizes=icon_sizes)
    master.resize((512, 512), Image.Resampling.LANCZOS).save(
        ASSETS / "mouseloom-icon.png", format="PNG"
    )
    master.resize((256, 256), Image.Resampling.LANCZOS).save(
        DOCS / "icon-256.png", format="PNG"
    )
    montage(master).save(DOCS / "icon-montage.png", format="PNG")
    print(
        f"Wrote {ASSETS / 'mouseloom.ico'}, mouseloom-icon.png, "
        "docs/assets/icon-256.png and icon-montage.png"
    )


if __name__ == "__main__":
    main()
