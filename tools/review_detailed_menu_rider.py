#!/usr/bin/env python3
"""Assemble explicitly labelled reference/model review sheets from actual renders."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageOps
ROOT=Path(__file__).resolve().parents[1];OUT=ROOT/'docs/testing/detailed-menu-rider'
font_path='/usr/share/fonts/google-noto/NotoSans-Regular.ttf'
try:font=ImageFont.truetype(font_path,25);small=ImageFont.truetype(font_path,18)
except OSError:font=ImageFont.load_default();small=font

def sheet(name,items,width=1500,height=1150):
 out=Image.new('RGB',(width,height),'#171c23');draw=ImageDraw.Draw(out);cell=width//len(items)
 for i,(label,path,crop) in enumerate(items):
  im=Image.open(path).convert('RGB')
  if crop:im=im.crop(crop)
  scale=min((cell-30)/im.width,(height-120)/im.height)
  im=im.resize((round(im.width*scale),round(im.height*scale)),Image.Resampling.LANCZOS)
  out.paste(im,(i*cell+(cell-im.width)//2,65+(height-135-im.height)//2))
  draw.text((i*cell+22,20),label,font=font,fill='#e7e4db')
 draw.text((22,height-35),'Original skinned 3D candidate • faceted low-poly direction • live game model unchanged',font=small,fill='#b8bdc6')
 out.save(OUT/name)
sheet('menu-reference-comparison.png',[
 ('Menu reference',ROOT/'docs/ui/generated/screens/riders.png',(160,125,415,865)),
 ('Model • front',OUT/'front.png',(220,50,880,1380)),
 ('Model • three-quarter',OUT/'hero.png',(210,50,900,1380))])
sheet('front-back-side.png',[(n.title(),OUT/(n+'.png'),(190,50,910,1380)) for n in ['front','back','side']])
print('Created two labelled review sheets from the final renders')
