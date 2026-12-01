"""Menu-reference likeness pass. Original mesh authored in the target standing view,
then inverse-skinned onto the unchanged source authoring rig. No physics changes.
Blender 4.5 LTS, no third-party model or texture.
"""
import bpy,math,pathlib,json,sys
from mathutils import Vector,Matrix,Quaternion
ROOT=pathlib.Path(__file__).resolve().parents[1];OUT=ROOT/'art/approved-rider';REVIEW=ROOT/'docs/testing/approved-rider'
OUT.mkdir(parents=True, exist_ok=True);REVIEW.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True);bpy.ops.import_scene.gltf(filepath=str(ROOT/'art/source/rider.glb'))
rig=next(o for o in bpy.context.scene.objects if o.type=='ARMATURE');original={b.name:[list(r) for r in b.matrix_local] for b in rig.data.bones}
for o in list(bpy.context.scene.objects):
 if o.type=='MESH':bpy.data.objects.remove(o,do_unlink=True)
for side,s in [('L',1),('R',-1)]:
 for name,axis,angle in [('upper_arm.'+side,(0,1,0),s*math.radians(80)),('forearm.'+side,(0,0,1),s*math.radians(-6))]:
  b=rig.data.bones[name].matrix_local.to_quaternion();rig.pose.bones[name].rotation_quaternion=b.inverted()@Quaternion(axis,angle)@b
  if name.startswith('upper_arm'):rig.pose.bones[name].location=b.inverted()@Vector((-s*.05,0,0))
bpy.context.view_layer.update();reference_pose={b.name:b.matrix_basis.copy() for b in rig.pose.bones};skin={b.name:b.matrix@rig.data.bones[b.name].matrix_local.inverted() for b in rig.pose.bones}
MATS=[]
def material(name,hexcolor,rough=.62,metal=0):
 rgb=[int(hexcolor[i:i+2],16)/255 for i in [0,2,4]];rgb=[v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in rgb]
 m=bpy.data.materials.new(name);m.use_nodes=True;m.diffuse_color=(*rgb,1);p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*rgb,1);p.inputs['Roughness'].default_value=rough;p.inputs['Metallic'].default_value=metal;MATS.append(m);return len(MATS)-1
CHAR=material('Charcoal fitted leather','28282b');RED=material('Burgundy leather panels','801d32');IVORY=material('Muted ivory piping','c6bba6');ARMOR=material('Dark graphite protection','303034',.5,.08);EDGE=material('Armor bevel','3c3b40',.5,.06);GLOVE=material('Black gloves and boots','242427',.65);SOLE=material('Rubber sole','191c1e',.85);SILVER=material('Buckle and zip','9b9b95',.32,.75);HELMET=material('Deep red shell','b51b24',.52,.03);HELMETD=material('Chin red shade','882320',.38);GASKET=material('Visor gasket','141b1e',.7);VISOR=material('Wraparound silver visor','c3cbd0',.17,.88)
V=[];F=[];C=[];W=[];names=[];parts=[];AUTHORED=[]
def add(name,vs,fs,color,weights):
 if name.startswith(('Glove palm','Separate glove finger','Glove knuckle','Curved glove thumb')):
  side=1 if sum(p[0] for p in vs)>0 else -1
  vs=[(side*.274+(x-side*.274)*1.13,y,z) for x,y,z in vs]
 start=len(V)
 AUTHORED.extend(vs)
 parts.append({'name':name,'start':start,'count':len(vs)})
 for p in vs:
  ws=weights(p) if callable(weights) else weights;ws={k:w for k,w in ws.items() if w>0};total=sum(ws.values());ws={k:w/total for k,w in ws.items()};matrix=Matrix([[0.]*4 for _ in range(4)])
  for bone,w in ws.items():matrix+=skin[bone]*w
  V.append(tuple(matrix.inverted()@Vector(p)));W.append(ws)
 F.extend(tuple(start+i for i in f) for f in fs);C.extend(color(i,f) if callable(color) else color for i,f in enumerate(fs));names.append(name)
ANGLES=sorted(set([i*math.tau/12 for i in range(12)]+[.83,.91,1.2831853,1.3631853,4.92,5.00,math.tau-.83,math.tau-.91]))
def loft(name,rows,color,weights,side=1,angles=ANGLES):
 n=len(angles);vs=[(cx+side*rx*math.cos(a),cy+ry*math.sin(a),z) for z,cx,cy,rx,ry in rows for a in angles]
 if name.startswith('Anatomical sleeve'):
  vs=[(x,y,z-.04*max(0,min(1,(z-1.40)/.065))*max(0,min(1,(abs(x)-.15)/.07))) for x,y,z in vs]
 fs=[]
 for k in range(len(rows)-1):
  for j in range(n):
   a=k*n+j;b=k*n+(j+1)%n;c=b+n;d=a+n
   fs.extend([(a,b,c),(a,c,d)] if side>0 else [(a,c,b),(a,d,c)])
 fs.extend([tuple(range(n-1,-1,-1)) if side>0 else tuple(range(n)),tuple((len(rows)-1)*n+j for j in (range(n) if side>0 else range(n-1,-1,-1)))])
 add(name,vs,fs,color,weights)
def torso(p):
 z=p[2]
 if z<1.09:return {'pelvis':1}
 if z<1.25:
  t=(z-1.09)/.16;return {'spine':1-t,'chest':t}
 if z>1.35 and abs(p[0])>.10:
  t=min(.25,(abs(p[0])-.10)/.08*.25)*min(1,(z-1.35)/.10)
  return {'chest':1-t,'upper_arm.'+('L' if p[0]>0 else 'R'):t}
 return {'chest':1}
def limbcolor(i,f):
 j=(i//2)%len(ANGLES);a=(ANGLES[j]+(ANGLES[(j+1)%len(ANGLES)] if j+1<len(ANGLES) else math.tau))/2;a=min(a,math.tau-a)
 return RED if a<.83 else IVORY if a<.91 else CHAR
rows=[(1.055,0,.006,.139,.087),(1.11,0,.003,.130,.079),(1.205,0,0,.142,.086),(1.218,0,0,.145,.089),(1.30,0,.002,.168,.107),(1.355,0,.002,.180,.108),(1.41,0,.003,.185,.103),(1.465,0,.006,.168,.076),(1.503,0,0,.058,.052)]
def tc(i,f):
 if len(f)>3:return CHAR
 band=i//(2*len(ANGLES));return IVORY if band==2 else RED if band in (3,4) else CHAR
loft('Fitted jacket',rows,tc,torso)
loft('Close collar',[(1.48,0,0,.058,.051),(1.527,0,0,.058,.052)],CHAR,{'chest':1})
# The trouser halves join across the inner saddle as one closed silhouette.
pants_tops=[]
def armweight(p,side):
 z=p[2]
 if z>1.425:return {'chest':.25,'upper_arm.'+side:.75}
 if z>1.205:return {'upper_arm.'+side:1}
 if z>1.125:
  t=(1.205-z)/.08;return {'upper_arm.'+side:1-t,'forearm.'+side:t}
 return {'forearm.'+side:1}
def legweight(p,side):
 z=p[2]
 if z>.88:
  t=min(1,max(0,(1.065-z)/.16))*min(1,abs(p[0])/.075)
  return {'pelvis':1-t,'thigh.'+side:t}
 if z>.625:return {'thigh.'+side:1}
 if z>.535:
  t=(.625-z)/.09;return {'thigh.'+side:1-t,'shin.'+side:t}
 return {'shin.'+side:1}
def bootweight(p,side):
 t=max(0,min(1,(p[2]-.14)/.10));return {'foot.'+side:1-t,'shin.'+side:t}
def plate(name,outline,front,color,weights,depth=.007):
 # Thin fitted polygon with a beveled center, rather than detached spherical armor.
 cx=sum(x for x,z in outline)/len(outline);cz=sum(z for x,z in outline)/len(outline);n=len(outline)
 vs=[(x,front,z) for x,z in outline]+[(cx+(x-cx)*.74,front-depth,cz+(z-cz)*.80) for x,z in outline]
 if 'knee guard' in name or 'Instep panel' in name:
  profile=legs if 'knee guard' in name else boots
  fitted=[]
  for i,(x,y,z) in enumerate(vs):
   a,b=profile[0],profile[1]
   for ra,rb in zip(profile,profile[1:]):
    if ra[0]<=z<=rb[0]:a,b=ra,rb;break
   t=max(0,min(1,(z-a[0])/(b[0]-a[0])))
   _,xc,yc,rx,ry=[a[k]*(1-t)+b[k]*t for k in range(5)]
   surf=yc-ry*math.sqrt(max(0,1-((x-xc)/rx)**2))
   fitted.append((x,surf-.003-(abs(depth) if i>=n else 0),z))
  vs=fitted
 fs=[]
 for i in range(n):fs.append((i,(i+1)%n,(i+1)%n+n,i+n))
 fs.append(tuple(n+i for i in range(n)))
 area=sum(outline[i][0]*outline[(i+1)%n][1]-outline[(i+1)%n][0]*outline[i][1] for i in range(n))
 if (area>0)!=(front<0):fs=[tuple(reversed(f)) for f in fs]
 add(name,vs,fs,lambda i,f:color if i==n else EDGE,weights)
def path_tube(name,points,radii,color,weights,sides=8):
 vs=[];fs=[]
 for k,p in enumerate(points):
  p=Vector(p);t=(Vector(points[min(k+1,len(points)-1)])-Vector(points[max(0,k-1)])).normalized();u=t.cross(Vector((0,1,0))).normalized();v=t.cross(u)
  for j in range(sides):vs.append(tuple(p+(u*math.cos(j*math.tau/sides)+v*math.sin(j*math.tau/sides))*radii[k]))
 for k in range(len(points)-1):
  for j in range(sides):a=k*sides+j;b=k*sides+(j+1)%sides;fs.append((a,b,b+sides,a+sides))
 fs.extend([tuple(range(sides-1,-1,-1)),tuple((len(points)-1)*sides+j for j in range(sides))]);add(name,vs,fs,color,weights)
def box(name,c,size,col,weights):
 x,y,z=c;rx,ry,rz=[v/2 for v in size];v=[(x+a*rx,y+b*ry,z+d*rz) for a,b,d in [(-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1),(-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1)]]
 add(name,v,[(0,3,2,1),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,6,7)],col,weights)
for side,s in [('L',1),('R',-1)]:
 aw=lambda p,side=side:armweight(p,side);lw=lambda p,side=side:legweight(p,side);bw=lambda p,side=side:bootweight(p,side)
 arms=[(.949,s*.263,-.024,.030,.029),(1.00,s*.261,-.018,.040,.037),(1.085,s*.248,-.008,.045,.041),(1.155,s*.238,0,.036,.035),(1.205,s*.233,.005,.040,.040),(1.32,s*.213,.005,.049,.047),(1.40,s*.196,.005,.050,.049),(1.465,s*.18,.006,.047,.046)]
 def armcolor(i,f):
  j=(i//2)%len(ANGLES);a=(ANGLES[j]+(ANGLES[j+1] if j+1<len(ANGLES) else math.tau))/2
  return RED if 3.55<a<4.92 or 1.3631853<a<2.7331853 else IVORY if 4.92<a<5.00 or 1.2831853<a<1.3631853 else CHAR
 arms=[(z,cx,cy,rx*(1+.13*max(0,min(1,(z-.949)/.10))*max(0,min(1,(1.465-z)/.06))),ry*(1+.10*max(0,min(1,(z-.949)/.10))*max(0,min(1,(1.465-z)/.06)))) for z,cx,cy,rx,ry in arms]
 loft('Anatomical sleeve '+side,arms,armcolor,aw,s)
 # A cap wraps over the deltoid; a smaller overlapping lappet protects the bicep.
 # Beveled front and rear plates meet over the shoulder, with a smaller lower lappet.
 for part,outline0,depth in [
  ('Shoulder cap',[(.126,1.478),(.186,1.473),(.235,1.438),(.261,1.391),(.213,1.383),(.151,1.421)],.055),
  ('Bicep lappet',[(.211,1.396),(.255,1.392),(.259,1.361),(.247,1.337),(.220,1.352)],.048)]:
  outline=[(s*x,z) for x,z in outline0]
  if s<0:outline.reverse()
  # Shoulder protection is sewn to the yoke, so arms move underneath it.
  pw={'clavicle.'+side:1}
  plate(part+' front '+side,outline,-depth,ARMOR,pw,.008)
  # Mirror the front bevel across the sleeve for a matching back.
  start=len(V);before=len(parts)
  plate(part+' rear '+side,outline,depth,ARMOR,pw,-.008)
  n=len(outline)
  vs=[(x,y,z) for y in [-depth,depth] for x,z in outline]
  fs=[(j,(j+1)%n,(j+1)%n+n,j+n) for j in range(n)]
  add(part+' edge '+side,vs,fs,ARMOR,pw)
 loft('Elbow flex seam '+side,[(1.151,s*.239,-.001,.044,.042),(1.17,s*.236,.001,.045,.043)],GLOVE,aw,s)
 legs=[(.16,s*.131,0,.041,.046),(.29,s*.130,.004,.048,.050),(.40,s*.127,.008,.061,.066),(.48,s*.125,.003,.055,.061),(.545,s*.124,-.002,.050,.058),(.59,s*.121,-.006,.056,.064),(.635,s*.12,-.002,.059,.063),(.71,s*.112,.001,.061,.071),(.84,s*.104,.004,.072,.084)]
 legs=[(z,cx,cy,rx*(1+.13*max(0,min(1,(z-.31)/.09))),ry*(1+.10*max(0,min(1,(z-.31)/.09)))) for z,cx,cy,rx,ry in legs]
 # Connect each leg to a half-waist, sharing the curved inner saddle with its mirror.
 n=len(ANGLES)
 vs=[(cx+s*rx*math.cos(a),cy+ry*math.sin(a),z) for z,cx,cy,rx,ry in legs for a in ANGLES]
 for a in ANGLES:
  ca,sa=math.cos(a),math.sin(a)
  vs.append((s*(.078+.078*ca),.004+.095*sa,1.065-.150*max(0,-ca)))
 fs=[]
 for k in range(len(legs)):
  for j in range(n):
   a=k*n+j;b=k*n+(j+1)%n;c=b+n;d=a+n
   fs.extend([(a,b,c),(a,c,d)] if s>0 else [(a,c,b),(a,d,c)])
 add('Continuous tailored trousers '+side,vs,fs,limbcolor,lw)
 pants_tops.append(vs[-n:])
 outline=[(s*x,z) for x,z in [(.095,.624),(.145,.629),(.174,.582),(.164,.510),(.134,.484),(.092,.509),(.075,.581)]]
 if s<0:outline.reverse()
 outline=[(s*.124+(x-s*.124)*1.12,z) for x,z in outline]
 plate('Angular knee guard '+side,outline,-.068,ARMOR,lw,.014)
 boots=[(.025,s*.131,-.058,.058,.116),(.047,s*.131,-.058,.059,.117),(.070,s*.131,-.055,.057,.113),(.105,s*.131,-.035,.050,.085),(.145,s*.131,-.004,.043,.051),(.205,s*.131,.002,.045,.051),(.255,s*.130,.002,.048,.053)]
 loft('Sculpted riding boot '+side,boots,lambda i,f:SOLE if i<2*len(ANGLES) else GLOVE,bw)
 loft('Wide boot cuff '+side,[(.245,s*.130,.001,.052,.059),(.253,s*.130,.001,.056,.062),(.298,s*.130,.001,.056,.062),(.306,s*.130,.001,.052,.059)],GLOVE,bw)
 outline=[(s*x,z) for x,z in [(.097,.16),(.13,.175),(.165,.16),(.176,.10),(.13,.095),(.086,.10)]]
 if s<0:outline.reverse()
 plate('Instep panel '+side,outline,-.057,GLOVE,bw,.004)
 # Separate fingers and a curved thumb in a relaxed, natural hanging pose.
 hand={'hand.'+side:1}
 loft('Glove cuff '+side,[(.910,s*.266,-.031,.037,.029),(.964,s*.262,-.026,.036,.029)],GLOVE,hand)
 loft('Glove palm '+side,[(.834,s*.279,-.041,.035,.019),(.883,s*.274,-.037,.039,.023),(.928,s*.268,-.031,.031,.022)],GLOVE,hand)
 for j,(x,length) in enumerate([(.251,.075),(.271,.084),(.291,.077),(.309,.06)]):
  pts=[(s*x,-.04,.849),(s*(x+.003),-.046,.823),(s*(x-.001),-.069,.849-length+.018),(s*(x-.010),-.079,.849-length+.010)]
  path_tube('Separate glove finger '+side+str(j),pts,[.010,.010,.0085,.006],GLOVE,hand,8)
  plate('Glove knuckle '+side+str(j),[(s*(x-.007),.86),(s*(x+.007),.86),(s*(x+.008),.843),(s*(x-.007),.843)],-.061,ARMOR,hand,.002)
 path_tube('Curved glove thumb '+side,[(s*.245,-.032,.889),(s*.233,-.047,.862),(s*.238,-.062,.836),(s*.244,-.065,.824)],[.014,.013,.011,.008],GLOVE,hand)
# Bridge corresponding medial vertices from waist front through crotch to waist back.
bridge_v=pants_tops[0]+pants_tops[1];bridge_f=[]
for j in range(len(ANGLES)):
 nj=(j+1)%len(ANGLES)
 mid=(ANGLES[j]+(ANGLES[j+1] if j+1<len(ANGLES) else math.tau))/2
 if math.cos(mid)>=0:continue
 ids=[j,j+len(ANGLES),nj+len(ANGLES),nj];unique=[]
 for i in ids:
  if not any((Vector(bridge_v[i])-Vector(bridge_v[k])).length<1e-7 for k in unique):unique.append(i)
 if len(unique)>=3:bridge_f.append(tuple(unique))
add('Continuous crotch saddle',bridge_v,bridge_f,CHAR,lambda p:legweight(p,'L' if p[0]>=0 else 'R'))
# Helmet proportions measured from the menu figure: about 6.5 helmet-heights overall.
helmet=[(1.525,0,-.021,.068,.082),(1.548,0,-.018,.090,.112),(1.590,0,-.010,.111,.135),(1.645,0,.003,.126,.137),(1.710,0,.006,.125,.130),(1.754,0,.009,.109,.113),(1.786,0,.010,.067,.077),(1.799,0,.010,.018,.028)]
loft('Faceted full-face shell',helmet,lambda i,f:HELMETD if i<2*len(ANGLES) else HELMET,{'head':1},angles=[i*math.tau/16 for i in range(16)])
def section(z):
 for a,b in zip(helmet,helmet[1:]):
  if a[0]<=z<=b[0]:
   t=(z-a[0])/(b[0]-a[0]);return [a[k]*(1-t)+b[k]*t for k in [2,3,4]]
SKYGLASS=material('Visor blue sky','7d99ae',.30,.36)
LIGHTGLASS=material('Visor bright reflection','becbd2',.27,.36)
GROUNDGLASS=material('Visor warm horizon','a69d84',.32,.30)
DARKGLASS=material('Visor slate reflection','506c80',.28,.40)
def visor(name,offset,seal=False):
 vs=[];n=13
 for k in range(4):
  for j in range(n):
   a=-1.32+2.64*j/(n-1)
   low=1.604+.034*(abs(a)/1.32)**2+.010*math.exp(-(a/.20)**2)
   top=1.716-.008*abs(a)
   if seal: low-=.006;top+=.006
   t=[0,.22,.60,1][k];z=low+(top-low)*t
   cy,rx,ry=section(z);vs.append(((rx+offset)*math.sin(a),cy-(ry+offset)*math.cos(a),z))
 fs=[];cols=[]
 for k in range(3):
  for j in range(n-1):
   a=k*n+j;fs.extend([(a,a+1,a+1+n),(a,a+1+n,a+n)])
   for t in [.67,.33]:
    stripe=j+t-k*.67
    col=GROUNDGLASS if k==0 else LIGHTGLASS if stripe<2.4 or 7.3<stripe<9.2 else SKYGLASS if stripe<7.3 else DARKGLASS
    cols.append(GASKET if seal else col)
 add(name,vs,fs,lambda i,f:cols[i],{'head':1})
visor('Shaped visor gasket',.004,True);visor('Angular silver-blue visor',.006)
for side,s in [('L',1),('R',-1)]:
 # Flush visor hinge discs, attached to the shell at the temples.
 vs=[(s*.126,.002,1.668)]
 for j in range(8):
  a=j*math.tau/8;vs.append((s*.128,.002+.024*math.cos(a),1.668+.030*math.sin(a)))
 fs=[(0,j+1,(j+1)%8+1) if s>0 else (0,(j+1)%8+1,j+1) for j in range(8)]
 add('Visor pivot '+side,vs,fs,HELMETD,{'head':1})
box('Helmet crown vent',(0,-.082,1.772),(.030,.007,.008),SILVER,{'head':1})
# Belt frame and zipper are restrained, matching the reference placement.
loft('Black belt',[(1.056,0,.004,.144,.098),(1.095,0,.004,.143,.098)],GLOVE,{'pelvis':1})
for x,z,sz in [(-.018,1.076,(.004,.007,.027)),(.018,1.076,(.004,.007,.027)),(0,1.064,(.036,.007,.004)),(0,1.088,(.036,.007,.004))]:box('Rectangular buckle frame',(x*1.55,-.099,1.076+(z-1.076)*1.35),(sz[0]*1.55,sz[1],sz[2]*1.35),SILVER,{'pelvis':1})
# Segmented zip follows the actual jacket cross section and weight field.
for name,halfwidth,offset,col in [('Zip binding',.0045,.0015,GASKET),('Zip seam',.001,.0025,EDGE)]:
 vs=[(x,cy-ry-offset,z) for z,cx,cy,rx,ry in rows for x in [-halfwidth,halfwidth]]
 fs=[(2*k,2*k+1,2*k+3,2*k+2) for k in range(len(rows)-1)]
 add(name,vs,fs,col,torso)
box('Zipper pull',(0,-.060,1.481),(.009,.004,.016),SILVER,{'chest':1})
for x in [-.095,.065]:
 for sy in [-1,1]:
  box('Belt loop',(x,sy*.083,1.078),(.018,.017,.055),CHAR,{'pelvis':1})
mesh=bpy.data.meshes.new('Original reference-proportioned skin');mesh.from_pydata(V,[],F);mesh.update();ob=bpy.data.objects.new('Menu likeness rider candidate',mesh);bpy.context.collection.objects.link(ob)
for mat in MATS:mesh.materials.append(mat)
for p,c in zip(mesh.polygons,C):p.material_index=c;p.use_smooth=False
# Bind weights are the existing project presentation rig; physics remains independent.
for b in rig.data.bones:ob.vertex_groups.new(name=b.name)
for i,ws in enumerate(W):
 for k,w in ws.items():ob.vertex_groups[k].add([i],w,'REPLACE')
mod=ob.modifiers.new('Unchanged source presentation rig','ARMATURE');mod.object=rig;ob.parent=rig
assert original=={b.name:[list(r) for r in b.matrix_local] for b in rig.data.bones}
# Four contact morphs curl individual finger tubes, in authored standing space.
ob.shape_key_add(name='Basis')
def bind_point(p,weights):
 matrix=Matrix([[0.]*4 for _ in range(4)])
 for name,w in weights.items():matrix+=skin[name]*w
 return matrix.inverted()@Vector(p)
for side,sig in [('L',1),('R',-1)]:
 for mode in ['Grip','Fist']:
  key=ob.shape_key_add(name='Context_'+mode+'.'+side)
  for part in parts:
   if not part['name'].startswith('Separate glove finger '+side):continue
   start=part['start'];count=part['count'];sides=8
   centers=[]
   for ring in range(4):centers.append(sum((Vector(AUTHORED[start+ring*sides+j]) for j in range(sides)),Vector())/sides)
   newcenters=[centers[0],centers[1].copy(),centers[2].copy(),centers[3].copy()]
   newcenters[1].y=-.064;newcenters[1].z=.822
   newcenters[2].y=-.091 if mode=='Grip' else -.085;newcenters[2].z=.818
   newcenters[3].y=-.102 if mode=='Grip' else -.077;newcenters[3].z=.838 if mode=='Grip' else .853
   for ring in range(4):
    oldt=(centers[min(ring+1,3)]-centers[max(0,ring-1)]).normalized()
    newt=(newcenters[min(ring+1,3)]-newcenters[max(0,ring-1)]).normalized()
    rot=oldt.rotation_difference(newt)
    for j in range(sides):
     vi=start+ring*sides+j
     p=newcenters[ring]+rot@(Vector(AUTHORED[vi])-centers[ring])
     key.data[vi].co=bind_point(p,W[vi])
# Pack the plain color and PBR values into one portable palette material.
# Uniform texel blocks, center UVs and no normal maps keep the low-poly faces crisp.
size=32;count=len(MATS)
def palette_image(name,path,channels):
 im=bpy.data.images.new(name,width=size*count,height=size,alpha=False)
 im.colorspace_settings.name='Non-Color';pixels=[]
 for _ in range(size):
  for color in channels:pixels.extend((*color,1)*size)
 im.pixels.foreach_set(pixels);im.filepath_raw=str(OUT/path);im.file_format='PNG';im.save();im.pack();return im
colors=[];orm=[]
for m in MATS:
 bs=m.node_tree.nodes['Principled BSDF'];linear=bs.inputs['Base Color'].default_value[:3]
 colors.append(tuple(v*12.92 if v<=.0031308 else 1.055*v**(1/2.4)-.055 for v in linear))
 orm.append((1,bs.inputs['Roughness'].default_value,bs.inputs['Metallic'].default_value))
base=palette_image('Rider palette','palette-basecolor.png',colors);base.colorspace_settings.name='sRGB'
packed=palette_image('Rider material properties','palette-orm.png',orm)
mat=bpy.data.materials.new('Rider palette PBR');mat.use_nodes=True;nt=mat.node_tree;bs=nt.nodes['Principled BSDF']
tex=nt.nodes.new('ShaderNodeTexImage');tex.image=base;tex.interpolation='Closest';nt.links.new(tex.outputs['Color'],bs.inputs['Base Color'])
tex=nt.nodes.new('ShaderNodeTexImage');tex.image=packed;tex.interpolation='Closest';sep=nt.nodes.new('ShaderNodeSeparateColor');nt.links.new(tex.outputs['Color'],sep.inputs['Color']);nt.links.new(sep.outputs['Green'],bs.inputs['Roughness']);nt.links.new(sep.outputs['Blue'],bs.inputs['Metallic'])
uv=mesh.uv_layers.new(name='Palette UV')
for poly,col in zip(mesh.polygons,C):
 for li in poly.loop_indices:uv.data[li].uv=((col+.5)/count,.5)
 poly.material_index=0
mesh.materials.clear();mesh.materials.append(mat)
(OUT/'palette.json').write_text(json.dumps({m.name:{'index':i,'srgb':colors[i],'roughness':orm[i][1],'metallic':orm[i][2]} for i,m in enumerate(MATS)},indent=2)+'\n')
# Verify that inverse skinning reconstructs the target authored standing view.
bpy.context.view_layer.update();deps=bpy.context.evaluated_depsgraph_get();evaluated=ob.evaluated_get(deps);em=evaluated.to_mesh();assert all(all(math.isfinite(x) for x in v.co) for v in em.vertices);errors=[(v.co-Vector(p)).length for v,p in zip(em.vertices,AUTHORED)];assert max(errors)<1e-5,max(errors);evaluated.to_mesh_clear()
for b in rig.pose.bones:b.matrix_basis=Matrix.Identity(4)
bpy.context.view_layer.update();bpy.ops.object.select_all(action='DESELECT');ob.select_set(True);rig.select_set(True);bpy.context.view_layer.objects.active=ob
bpy.ops.export_scene.gltf(filepath=str(OUT/'approved-rider.glb'),export_format='GLB',use_selection=True,export_animations=False,export_skins=True,export_morph=True)
for b in rig.pose.bones:b.matrix_basis=reference_pose[b.name]
bpy.context.view_layer.update()
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.samples=40;scene.cycles.use_denoising=True;scene.view_settings.view_transform='AgX'
scene.world=bpy.data.worlds.new('Neutral studio');scene.world.use_nodes=True
scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.55,.60,.68,1)
scene.world.node_tree.nodes['Background'].inputs[1].default_value=.40
scene.view_settings.look='AgX - Medium High Contrast'
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,.02));floor=bpy.context.object
floor.name='Studio floor (not exported)'
ground=bpy.data.materials.new('Neutral floor');ground.diffuse_color=(.42,.44,.47,1);floor.data.materials.append(ground)
for loc,power,size,col in [((-3,-4,5),360,4,(1,.96,.93)),((3,-2,3),190,4,(.88,.94,1)),((1,3,4),460,3,(1,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);l=bpy.context.object;l.data.energy=power;l.data.size=size;l.data.color=col;l.rotation_euler=(Vector((0,0,1))-l.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(.45,-5,1.08));camera=bpy.context.object;camera.rotation_euler=(Vector((0,0,.91))-camera.location).to_track_quat('-Z','Y').to_euler();camera.data.type='ORTHO';camera.data.ortho_scale=1.96;scene.camera=camera;scene.render.resolution_x=900;scene.render.resolution_y=1400;scene.render.resolution_percentage=100
bpy.context.preferences.filepaths.save_version=0
bpy.data.orphans_purge(do_recursive=True)
for screen in bpy.data.screens:
 for area in screen.areas:
  if area.type=='VIEW_3D':
   space=area.spaces.active;space.region_3d.view_distance=3.1;space.region_3d.view_location=(0,0,.91)
   space.region_3d.view_rotation=Quaternion((1,0,0),math.radians(84));space.region_3d.view_perspective='ORTHO'
   space.shading.type='MATERIAL'
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'approved-rider.blend'))
for name,loc in ([] if '--no-render' in sys.argv else [('front',(0,-5,1.35)),('angle',(2.5,-4.33,1.35)),('back',(0,5,1.35)),('side',(5,0,1.35))]):
 camera.location=loc;camera.rotation_euler=(Vector((0,0,.91))-camera.location).to_track_quat('-Z','Y').to_euler()
 scene.render.filepath=str(REVIEW/(name+'.png'));bpy.ops.render.render(write_still=True)
mesh.calc_loop_triangles()
(OUT/'manifest.json').write_text(json.dumps({'status':'3D reconstruction from approved sheets; native integration pending','triangles':len(mesh.loop_triangles),'materials':1,'authoring_bones':len(rig.data.bones),'standing_reconstruction_max_error_m':max(errors),'morphs':[k.name for k in ob.data.shape_keys.key_blocks],'vertices':len(mesh.vertices),'original_bind_matrices_unchanged':True,'physics_changed':False,'authored_in_reference_standing_pose':True,'reference_helmet_height_m':.274,'overall_height_m':1.799,'references':['art/reference-rider/menu-rider-low-poly-v2.png','art/reference-rider/menu-rider-angle-back-v2.png']},indent=2)+'\n')
print('APPROVED_REFERENCE_BUILD_COMPLETE',flush=True)
