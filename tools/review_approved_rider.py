"""Compose labelled review sheets from actual GLB renders and selected references."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'docs/testing/approved-rider'
FONT = '/usr/share/fonts/google-noto/NotoSans-Regular.ttf'
try:
    title = ImageFont.truetype(FONT, 30)
    small = ImageFont.truetype(FONT, 20)
except OSError:
    title = small = ImageFont.load_default()


def sheet(filename, items):
    width, height = 1800, 1320
    cell = width // len(items)
    canvas = Image.new('RGB', (width, height), '#182028')
    draw = ImageDraw.Draw(canvas)
    for i, (label, path, crop) in enumerate(items):
        im = Image.open(path).convert('RGB')
        if crop:
            im = im.crop(crop)
        scale = min((cell - 28) / im.width, (height - 130) / im.height)
        im = im.resize((round(im.width * scale), round(im.height * scale)), Image.Resampling.LANCZOS)
        canvas.paste(im, (i * cell + (cell - im.width) // 2, 70 + (height - 140 - im.height) // 2))
        draw.text((i * cell + 22, 22), label, font=title, fill='#edf0f2')
    draw.text((22, height - 35), 'RoadDash rider | actual exported 3D model | 4,744 triangles | one PBR material', font=small, fill='#b9c5cf')
    canvas.save(OUT / filename)


sheet('turnaround.png', [(label, OUT / (name + '.png'), (160, 30, 740, 1380))
                         for label, name in [('Front', 'front'), ('30-degree view', 'angle'), ('Back', 'back')]])
sheet('comparison.png', [
    ('Reference', ROOT / 'art/reference-rider/menu-rider-low-poly-v2.png', (980, 10, 1370, 1000)),
    ('3D front', OUT / 'front.png', (160, 30, 740, 1380)),
    ('3D angled', OUT / 'angle.png', (160, 30, 740, 1380)),
])
print('Created labelled turnaround and reference comparison from actual renders.')
