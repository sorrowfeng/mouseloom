"""Generate Mouseloom's application icon (needs Pillow; not needed to build).

Usage:
    python scripts/make_icon.py

The mark is designed for the small places it actually lives: an upright cream
mouse with a dark scroll slot and teal wheel on a deep-ink tile. The palette
follows Mouseloom Light/Dark (and Still before it): ink, cream, teal, a single
gold spark. Detail that cannot survive 16px is kept to the background so the
silhouette stays readable.

Writes:
    crates/mouseloom-app/assets/mouseloom.ico
    crates/mouseloom-app/assets/mouseloom-icon.png
    docs/assets/icon-montage.png
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates" / "mouseloom-app" / "assets"
DOCS = ROOT / "docs" / "assets"
SIZE = 1024

INK = "#0B1210"
INK_2 = "#10251D"
FOREST = "#173B2E"
TEAL = "#3AA99F"
TEAL_DEEP = "#247D75"
TEAL_BRIGHT = "#58C7BB"
CREAM = "#F4F0E3"
CREAM_LIGHT = "#FCFAF3"
CREAM_SHADE = "#E6E0D1"
GOLD = "#DEB552"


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


def sparkle(draw: ImageDraw.ImageDraw, cx: int, cy: int, radius: int, fill: str) -> None:
    inner = round(radius * 0.28)
    points = [
        (cx, cy - radius),
        (cx + inner, cy - inner),
        (cx + radius, cy),
        (cx + inner, cy + inner),
        (cx, cy + radius),
        (cx - inner, cy + inner),
        (cx - radius, cy),
        (cx - inner, cy - inner),
    ]
    draw.polygon(points, fill=fill)


def make_icon() -> Image.Image:
    # 1. Deep-ink tile with a subtle top-to-bottom gradient and clipped glow.
    canvas = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    tile_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(tile_mask).rounded_rectangle((30, 30, 994, 994), radius=240, fill=255)
    background = vertical_gradient((27, 64, 51), (11, 20, 17))
    canvas.paste(background, (0, 0), tile_mask)

    glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    glow_draw = ImageDraw.Draw(glow)
    glow_draw.ellipse((116, 96, 908, 888), fill=(36, 125, 117, 190))
    glow = glow.filter(ImageFilter.GaussianBlur(74))
    glow.putalpha(ImageChops.multiply(glow.getchannel("A"), tile_mask))
    canvas.alpha_composite(glow)

    draw = ImageDraw.Draw(canvas)
    # A quiet orbit ring — decorative at large sizes, harmlessly absent at 16px.
    draw.ellipse((138, 138, 886, 886), outline=(88, 199, 187, 62), width=10)
    draw.arc((118, 118, 906, 906), 198, 262, fill=(88, 199, 187, 170), width=14)
    draw.rounded_rectangle(
        (58, 58, 966, 966), radius=218, outline=(64, 110, 91, 150), width=8
    )

    # 2. The mouse, kept upright and centred for an unmistakable 16px silhouette.
    body_box = (338, 194, 686, 838)
    shadow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shadow_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shadow_mask).rounded_rectangle(
        (body_box[0], body_box[1] + 30, body_box[2], body_box[3] + 30),
        radius=174,
        fill=150,
    )
    shadow = shadow_mask.filter(ImageFilter.GaussianBlur(34))
    shadow_rgba = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shadow_rgba.putalpha(shadow)
    canvas.alpha_composite(shadow_rgba)

    mouse = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    md = ImageDraw.Draw(mouse)
    # Body and top shell.
    md.rounded_rectangle(body_box, radius=174, fill=CREAM)
    top_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(top_mask).rounded_rectangle(body_box, radius=174, fill=255)
    shell = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shell)
    sd.rectangle((0, 0, SIZE, 462), fill=CREAM_LIGHT)
    shell.putalpha(ImageChops.multiply(shell.getchannel("A"), top_mask))
    mouse.alpha_composite(shell)
    md = ImageDraw.Draw(mouse)
    # Lower-body shade, clipped to the body by a soft gradient strip.
    shade = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shade_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shade_mask).rounded_rectangle((338, 728, 686, 838), radius=132, fill=82)
    shade.putalpha(ImageChops.multiply(shade_mask.filter(ImageFilter.GaussianBlur(42)), top_mask))
    shade_color = Image.new("RGBA", (SIZE, SIZE), (19, 35, 29, 0))
    shade_color.putalpha(shade.getchannel("A"))
    mouse.alpha_composite(shade_color)
    md = ImageDraw.Draw(mouse)

    # Seam between the click shell and palm rest.
    seam_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(seam_mask).rectangle((330, 458, 694, 480), fill=255)
    seam_mask = ImageChops.multiply(seam_mask, top_mask)
    seam = Image.new("RGBA", (SIZE, SIZE), INK_2)
    seam.putalpha(seam_mask.point(lambda v: int(v * 0.9)))
    mouse.alpha_composite(seam)
    md = ImageDraw.Draw(mouse)

    # Scroll slot and bright teal wheel: the strongest small-size detail.
    md.rounded_rectangle((462, 260, 562, 458), radius=50, fill=INK_2)
    md.rounded_rectangle((485, 286, 539, 376), radius=27, fill=TEAL_BRIGHT)
    md.rounded_rectangle((496, 400, 528, 412), radius=6, fill="#2D5849")
    md.rounded_rectangle((496, 428, 528, 440), radius=6, fill="#2D5849")

    # Side buttons. They protrude just enough to make the silhouette a mouse.
    md.rounded_rectangle((666, 486, 750, 586), radius=30, fill=TEAL_BRIGHT)
    md.rounded_rectangle((666, 602, 750, 702), radius=30, fill=GOLD)
    # A thin ink edge between the body and the side buttons keeps them legible.
    md.rounded_rectangle((660, 578, 750, 594), radius=8, fill=INK_2)

    canvas.alpha_composite(mouse)

    # 3. One warm spark, echoing Still's restrained accent color.
    draw = ImageDraw.Draw(canvas)
    sparkle(draw, 828, 236, 62, GOLD)
    draw.ellipse((184, 760, 220, 796), fill=TEAL_BRIGHT)

    # Clip the outermost glow/shadow to the rounded tile.
    clipped = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    clipped.paste(canvas, (0, 0), tile_mask)
    return clipped


def montage(master: Image.Image) -> Image.Image:
    """Show how the icon reads at the sizes Windows actually uses."""
    sizes = [16, 24, 32, 48, 64, 128, 256]
    canvas = Image.new("RGBA", (1180, 328), (18, 18, 16, 255))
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

    icon_sizes = [(256, 256), (128, 128), (96, 96), (64, 64), (48, 48), (40, 40), (32, 32), (24, 24), (20, 20), (16, 16)]
    master.save(ASSETS / "mouseloom.ico", format="ICO", sizes=icon_sizes)
    master.resize((512, 512), Image.Resampling.LANCZOS).save(
        ASSETS / "mouseloom-icon.png", format="PNG"
    )
    # A 256px preview makes the README header lighter; keep it alongside.
    master.resize((256, 256), Image.Resampling.LANCZOS).save(
        DOCS / "icon-256.png", format="PNG"
    )
    montage(master).save(DOCS / "icon-montage.png", format="PNG")
    print(f"Wrote {ASSETS / 'mouseloom.ico'}, mouseloom-icon.png, and docs/assets/icon-montage.png")


if __name__ == "__main__":
    main()
