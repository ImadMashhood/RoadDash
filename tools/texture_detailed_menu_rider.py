#!/usr/bin/env python3
"""Reproducible original micrograin layered onto the project's original UV atlas."""
from pathlib import Path
import struct,json,io
import numpy as np
from PIL import Image,ImageFilter
ROOT=Path(__file__).resolve().parents[1];OUT=ROOT/'art/detailed-rider/textures';OUT.mkdir(parents=True,exist_ok=True)
b=(ROOT/'art/source/rider.glb').read_bytes();n=struct.unpack_from('<I',b,12)[0];doc=json.loads(b[20:20+n]);binary=b[28+n:]
source={}
for item in doc['images']:
 view=doc['bufferViews'][item['bufferView']];off=view.get('byteOffset',0)
 source[item['name']]=Image.open(io.BytesIO(binary[off:off+view['byteLength']])).convert('RGB')
rng=np.random.default_rng(219);size=2048
noise=rng.integers(0,256,(size,size),dtype=np.uint8)
height=np.asarray(Image.fromarray(noise).filter(ImageFilter.GaussianBlur(.8)),dtype=float)/255
height+=.25*np.asarray(Image.fromarray(noise).filter(ImageFilter.GaussianBlur(3)),dtype=float)/255
# A fine leather cell field and tiny directional scuffs, not copied photography.
y,x=np.mgrid[:size,:size];grain=(height-height.mean())
normal=np.asarray(source['Rider_Normal'],dtype=float)/127.5-1
normal[:,:,0]+=np.gradient(height,axis=1)*.65;normal[:,:,1]+=np.gradient(height,axis=0)*.65
normal/=np.maximum(np.linalg.norm(normal,axis=2)[:,:,None],.001)
Image.fromarray(np.uint8(np.clip((normal+1)*127.5,0,255))).save(OUT/'Detailed_Normal.png')
base=np.asarray(source['Rider_BaseColor'],dtype=float)/255
base=np.clip(base*(1+grain[:,:,None]*.12),0,1)
Image.fromarray(np.uint8(base*255)).save(OUT/'Detailed_BaseColor.png')
rough=np.asarray(source['Rider_Roughness'],dtype=float)/255
rough[:,:,1]=np.clip(rough[:,:,1]+grain*.20,0,1)
Image.fromarray(np.uint8(rough*255)).save(OUT/'Detailed_Roughness.png')
# Separate full-coverage tile for newly modeled sewn leather and molded armor.
n=np.stack([np.gradient(height,axis=1)*.8,np.gradient(height,axis=0)*.8,np.ones_like(height)],axis=2);n/=np.linalg.norm(n,axis=2)[:,:,None]
Image.fromarray(np.uint8((n+1)*127.5)).resize((512,512),Image.Resampling.LANCZOS).save(OUT/'Detail_Grain_Normal.png')
print('Four original portable texture maps generated with deterministic seed 219')
