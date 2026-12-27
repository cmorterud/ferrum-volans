"""Draws the game's icon: icon.png and icon.ico, next to this file. Needs Pillow. Only to be run again to change it."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

here = Path(__file__).parent
size, big = 1024, 2048
bone, orange, dark = (246, 244, 238), (250, 112, 38), (14, 16, 24)
picture = Image.new("RGBA", (big, big), (0, 0, 0, 0))
draw = ImageDraw.Draw(picture)
# The margin that icons on a Mac have.
edge = big * 100 // 1024
draw.rounded_rectangle((edge, edge, big - edge, big - edge), radius=big * 185 // 1024, fill=dark)
font = ImageFont.truetype(str(here / "../../crates/mech-app/assets/fonts/SairaStencilOne-Regular.ttf"), big * 480 // 1024)
draw.text((big / 2, big * 0.47), "FV", font=font, fill=bone, anchor="mm")
draw.rectangle((big * 0.2, big * 0.735, big * 0.8, big * 0.765), fill=orange)
picture = picture.resize((size, size), Image.Resampling.LANCZOS)
picture.save(here / "icon.png")
picture.save(here / "icon.ico", sizes=[(side, side) for side in (16, 32, 48, 64, 128, 256)])
