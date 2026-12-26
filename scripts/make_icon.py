"""Generate Mouseloom's app icon (needs Pillow; not needed to build the app).

Usage:
    python scripts/make_icon.py
Writes:
    crates/mouseloom-app/assets/mouseloom.ico
    crates/mouseloom-app/assets/mouseloom-icon.png
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates" / "mouseloom-app" / "assets"
SIZE = 1024

GREEN = "#173B2E"
GREEN_LIGHT = "#285744"
LIME = "#C8F16D"
LIME_LIGHT = "#E5F7B7"
CREAM = "#F4F0E3"
ORANGE = "#E99A70"


def make_icon() -> Image.Image:
    canvas = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(canvas)

    # Deep-green rounded tile with a barely-there inset hairline.
    draw.rounded_rectangle((28, 28, SIZE - 28, SIZE - 28), radius=238, fill=GREEN)
    draw.rounded_rectangle(
        (56, 56, SIZE - 56, SIZE - 56),
        radius=214,
        outline=GREEN_LIGHT,
        width=7,
    )

    # A soft decorative halo behind the mouse.
    halo = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    halo_draw = ImageDraw.Draw(halo)
    halo_draw.ellipse((142, 128, 882, 868), fill=(200, 241, 109, 18))
    halo = halo.filter(ImageFilter.GaussianBlur(4))
    canvas.alpha_composite(halo)
    draw = ImageDraw.Draw(canvas)
    draw.ellipse((138, 124, 886, 872), outline="#325F4B", width=8)
    draw.arc((168, 154, 856, 842), 196, 250, fill=LIME, width=12)

    # The mouse is drawn on its own layer so it can be tilted as one object.
    mouse = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    mouse_draw = ImageDraw.Draw(mouse)
    body_box = (360, 168, 656, 842)
    body_mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(body_mask).rounded_rectangle(body_box, radius=170, fill=255)
    mouse_draw.rounded_rectangle(body_box, radius=170, fill=LIME)

    # Lighter top shell / click area, clipped to the rounded body.
    top_shell = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    ImageDraw.Draw(top_shell).rounded_rectangle(
        (360, 168, 656, 488), radius=150, fill=LIME_LIGHT
    )
    top_shell.putalpha(ImageChops.multiply(top_shell.getchannel("A"), body_mask))
    mouse.alpha_composite(top_shell)

    # Center seam and wheel.
    mouse_draw = ImageDraw.Draw(mouse)
    mouse_draw.line((508, 175, 508, 482), fill=GREEN, width=11)
    mouse_draw.line((360, 482, 656, 482), fill=GREEN, width=11)
    mouse_draw.rounded_rectangle((458, 246, 558, 458), radius=50, fill=GREEN)
    mouse_draw.rounded_rectangle((481, 271, 535, 345), radius=24, fill=CREAM)
    mouse_draw.rounded_rectangle((490, 360, 526, 379), radius=9, fill="#3B6853")
    mouse_draw.rounded_rectangle((490, 398, 526, 417), radius=9, fill="#3B6853")

    # A small side button to make the silhouette unmistakably a mouse.
    mouse_draw.rounded_rectangle((646, 442, 704, 584), radius=28, fill=CREAM)
    mouse_draw.rounded_rectangle((664, 467, 680, 535), radius=8, fill=ORANGE)

    tilted = mouse.rotate(-13, resample=Image.Resampling.BICUBIC, center=(512, 512))
    # Drop shadow under the mouse.
    shadow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shadow_alpha = tilted.getchannel("A").point(lambda value: int(value * 0.33))
    shadow.paste((7, 26, 19, 255), (0, 34), shadow_alpha)
    shadow = shadow.filter(ImageFilter.GaussianBlur(24))
    canvas.alpha_composite(shadow)
    canvas.alpha_composite(tilted)

    # Brand confetti: one orange spark and one tiny lime dot.
    draw = ImageDraw.Draw(canvas)
    cx, cy = 815, 226
    spark = [
        (cx, cy - 58),
        (cx + 17, cy - 17),
        (cx + 58, cy),
        (cx + 17, cy + 17),
        (cx, cy + 58),
        (cx - 17, cy + 17),
        (cx - 58, cy),
        (cx - 17, cy - 17),
    ]
    draw.polygon(spark, fill=ORANGE)
    draw.ellipse((822, 734, 872, 784), fill=LIME)
    draw.ellipse((188, 700, 214, 726), fill=CREAM)

    return canvas


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    icon = make_icon()
    icon.save(
        ASSETS / "mouseloom.ico",
        format="ICO",
        sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)],
    )
    icon.resize((256, 256), Image.Resampling.LANCZOS).save(
        ASSETS / "mouseloom-icon.png", format="PNG"
    )
    print(f"Wrote {ASSETS / 'mouseloom.ico'} and mouseloom-icon.png")


if __name__ == "__main__":
    main()

