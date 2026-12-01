#!/usr/bin/env python3
"""Blender 4.5 LTS: original detailed rider, preserving the source authoring rig.
Run: blender -b -t 8 --python tools/build_detailed_menu_rider.py
Outputs isolated editable source, skinned GLB and physically rendered review views.
Never writes the live rider, physics, binding JSON, palettes or game mesh bundle.
"""
import bpy, bmesh, math, json, hashlib, pathlib, random
from mathutils import Vector, Matrix, Quaternion
from mathutils.kdtree import KDTree
from mathutils.bvhtree import BVHTree
from mathutils.geometry import barycentric_transform
ROOT=pathlib.Path(__file__).resolve().parents[1]
OUT=ROOT/'art/detailed-rider'; TEX=OUT/'textures'; REVIEW=ROOT/'docs/testing/detailed-menu-rider'
for p in [OUT,TEX,REVIEW]:p.mkdir(parents=True,exist_ok=True)
random.seed(219)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(ROOT/'art/source/rider.glb'))
rig=next(o for o in bpy.context.scene.objects if o.type=='ARMATURE')
body=next(o for o in bpy.context.scene.objects if o.type=='MESH')
body.name='Rider • tailored leather foundation';rig.name='RoadDash • original twenty-bone presentation rig'
rig['physics']='Presentation only; no physical bodies, collision, muscles or joints are authored here.'
original_bones={b.name:[list(row) for row in b.matrix_local] for b in rig.data.bones}
# Preserve the deliberate original facets and silhouette. No subdivision or smoothing.
# Detail means authored construction, not inflated rounded forms or dense tessellation.
bpy.context.view_layer.objects.active=body
for p in body.data.polygons:p.use_smooth=False
print('Preserved faceted source surface',len(body.data.vertices),flush=True)
# The atlas is original project artwork; expose its images for normal DCC workflows.
for im in list(bpy.data.images):
 if im.name.startswith('Rider_'):
  im.filepath_raw=str(TEX/(im.name+'.png'));im.file_format='PNG';im.save()
# Preserve the source's per-face atlas and color regions without changing UVs.
# Portable micrograin is subtle; flat polygon normals carry the low-poly style.
for m in body.data.materials:
 if not m or not m.use_nodes:continue
 for node in m.node_tree.nodes:
  if node.type=='TEX_IMAGE' and node.image and node.image.name.startswith('Rider_'):
   suffix=node.image.name.removeprefix('Rider_')
   path=TEX/('Detailed_'+suffix+'.png')
   if path.exists():
    node.image=bpy.data.images.load(str(path),check_existing=True)
    if suffix!='BaseColor':node.image.colorspace_settings.name='Non-Color'
  if node.type=='NORMAL_MAP':node.inputs['Strength'].default_value=.32
 bs=m.node_tree.nodes.get('Principled BSDF')
 for link in list(bs.inputs['Roughness'].links):m.node_tree.links.remove(link)
 if 'visor' in m.name.lower() and 'silver' in m.name.lower():
  bs.inputs['Metallic'].default_value=.94;bs.inputs['Roughness'].default_value=.15
  for link in list(bs.inputs['Normal'].links):m.node_tree.links.remove(link)
 elif 'Helmet' in m.name:
  bs.inputs['Coat Weight'].default_value=.2;bs.inputs['Coat Roughness'].default_value=.3;bs.inputs['Roughness'].default_value=.37
 elif 'leather' in m.name.lower():bs.inputs['Roughness'].default_value=.72;bs.inputs['Metallic'].default_value=0
 else:bs.inputs['Roughness'].default_value=.55
# Replace the old disconnected shoulder armor islands with an angular fitted shell.
bm=bmesh.new();bm.from_mesh(body.data)
remove=[]
for f in bm.faces:
 c=f.calc_center_median()
 if f.material_index in [5,6] and .16<abs(c.x)<.38 and c.z>1.36:remove.append(f)
bmesh.ops.delete(bm,geom=remove,context='FACES');bm.to_mesh(body.data);bm.free()
# Surface projection and interpolated weight transfer keep details fitted and deformable.
kd=KDTree(len(body.data.vertices))
for v in body.data.vertices:kd.insert(v.co,v.index)
kd.balance()
body.data.calc_loop_triangles()
triangles=[tuple(t.vertices) for t in body.data.loop_triangles]
bvh=BVHTree.FromPolygons([v.co for v in body.data.vertices],triangles,all_triangles=True)
objects=[body];counts={}
def material(name,color,rough=.5,metal=0):
 m=bpy.data.materials.new(name);m.diffuse_color=(*color,1);m.use_nodes=True
 p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*color,1);p.inputs['Roughness'].default_value=rough;p.inputs['Metallic'].default_value=metal
 return m
leather=material('Detail • charcoal grained leather',(.029,.032,.037),.57)
red=material('Detail • oxblood panel edges',(.19,.025,.037),.5)
rubber=material('Detail • rubber channels',(.008,.010,.013),.78)
armor=material('Detail • graphite protective armor',(.035,.04,.046),.6,.05)
edge=material('Detail • armor edge highlights',(.13,.14,.15),.39,.25)
thread=material('Detail • warm grey double stitching',(.14,.13,.115),.73)
ivory=material('Detail • ivory reflective seam',(.52,.49,.40),.4,.18)
metal=material('Detail • brushed nickel hardware',(.39,.41,.43),.29,.82)
blackmetal=material('Detail • blackened hardware',(.024,.028,.033),.35,.72)
# Full-coverage portable tile for new leather and armor UVs.
for m in [leather,red,armor,rubber]:
 bs=m.node_tree.nodes.get('Principled BSDF')
 tex=m.node_tree.nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(TEX/'Detail_Grain_Normal.png'),check_existing=True);tex.image.colorspace_settings.name='Non-Color'
 normal=m.node_tree.nodes.new('ShaderNodeNormalMap');normal.inputs['Strength'].default_value=.6
 m.node_tree.links.new(tex.outputs['Color'],normal.inputs['Color']);m.node_tree.links.new(normal.outputs['Normal'],bs.inputs['Normal'])
def finish(obj,name,mat,bone=None,smooth=False):
 obj.name=name;obj.data.materials.clear();obj.data.materials.append(mat)
 bpy.ops.object.select_all(action='DESELECT');obj.select_set(True)
 bpy.context.view_layer.objects.active=obj
 bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 # Bake object coordinates so every vertex shares the original bind-space.
 obj.data.transform(obj.matrix_world);obj.matrix_world=Matrix.Identity(4)
 for p in obj.data.polygons:p.use_smooth=smooth
 if not obj.data.uv_layers:obj.data.uv_layers.new(name='Detail UV')
 for g in body.vertex_groups:obj.vertex_groups.new(name=g.name)
 for v in obj.data.vertices:
  if bone:
   obj.vertex_groups[bone].add([v.index],1,'REPLACE')
  else:
   hit,normal,ti,distance=bvh.find_nearest(v.co)
   ids=triangles[ti];a,b,c=[body.data.vertices[i].co for i in ids]
   bary=barycentric_transform(hit,a,b,c,Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1)))
   weights={}
   for index,f in zip(ids,bary):
    for mem in body.data.vertices[index].groups:weights[mem.group]=weights.get(mem.group,0)+max(0,f)*mem.weight
   total=sum(weights.values())
   for index,w in weights.items():
    if w/total>.001:obj.vertex_groups[index].add([v.index],w/total,'REPLACE')
 mod=obj.modifiers.new('Same source skin','ARMATURE');mod.object=rig;obj.parent=rig
 objects.append(obj);counts[name.split(' • ')[0]]=counts.get(name.split(' • ')[0],0)+1
 return obj

def tube(name,points,radius,mat,bone=None,sides=6):
 cu=bpy.data.curves.new(name,'CURVE');cu.dimensions='3D';cu.resolution_u=1;cu.bevel_depth=radius;cu.bevel_resolution=0;cu.resolution_u=2
 sp=cu.splines.new('POLY');sp.points.add(len(points)-1)
 for p,v in zip(sp.points,points):p.co=(*v,1)
 ob=bpy.data.objects.new(name,cu);bpy.context.collection.objects.link(ob)
 bpy.ops.object.select_all(action='DESELECT');ob.select_set(True);bpy.context.view_layer.objects.active=ob;bpy.ops.object.convert(target='MESH')
 return finish(bpy.context.object,name,mat,bone)

def box(name,p,size,mat,bevel=.001,bone=None):
 bpy.ops.mesh.primitive_cube_add(size=1,location=p);ob=bpy.context.object;ob.scale=size
 bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if bevel:
  b=ob.modifiers.new('Manufactured radiused edges','BEVEL');b.width=bevel;b.segments=1;bpy.ops.object.modifier_apply(modifier=b.name)
 return finish(ob,name,mat,bone)

def ellipsoid(name,p,size,mat,bone=None,segments=10,rings=5):
 bpy.ops.mesh.primitive_uv_sphere_add(segments=segments,ring_count=rings,radius=1,location=p);ob=bpy.context.object;ob.scale=size
 return finish(ob,name,mat,bone)

def projected(x,z,front=True,offset=.0015):
 direction=Vector((0,1 if front else -1,0));hit,n,idx,dist=bvh.ray_cast(Vector((x,-.45 if front else .45,z)),direction,1)
 return hit+n*offset if hit else Vector((x,-.1 if front else .1,z))

def seam(name,coords,front=True,mat=thread,r=.00045,stitch=True):
 pts=[]
 for a,b in zip(coords,coords[1:]):
  n=max(2,int(math.dist(a,b)/.006))
  pts.extend(projected(a[0]+(b[0]-a[0])*t/n,a[1]+(b[1]-a[1])*t/n,front) for t in range(n))
 pts.append(projected(*coords[-1],front))
 tube(name+' • rolled edge',pts,r,mat)
 if stitch:
  for i in range(0,len(pts)-1,2):tube(name+' • stitch',pts[i:i+2],.00036,thread)
# A continuous weighted shoulder yoke closes the inherited separate-piece junction.
def shoulder_patch(name,side,sgn,mat,pad=False):
 xs=[.14,.185,.22,.25,.29,.325] if not pad else [.205,.235,.275,.31,.34]
 radii=[.048,.066,.087,.093,.088,.065] if not pad else [.086,.101,.104,.10,.084]
 vertices=[];faces=[]
 for x,r in zip(xs,radii):
  for j in range(7):
   angle=-1.36+j/6*2.72
   vertices.append((sgn*x,r*math.sin(angle),1.435+r*math.cos(angle)+( .004 if pad else 0)))
 for i in range(len(xs)-1):
  for j in range(6):
   k=i*7+j;face=(k,k+7,k+8,k+1)
   faces.append(face if sgn>0 else tuple(reversed(face)))
 me=bpy.data.meshes.new(name);me.from_pydata(vertices,[],faces);me.update()
 ob=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(ob)
 ob=finish(ob,name,mat,'upper_arm.'+side if pad else None,False)
 uv=ob.data.uv_layers.active
 for poly in ob.data.polygons:
  for li in poly.loop_indices:
   vi=ob.data.loops[li].vertex_index;uv.data[li].uv=(vi//7/(len(xs)-1),vi%7/6)
 if not pad:
  for v in ob.data.vertices:
   for group in ob.vertex_groups:group.remove([v.index])
   weight=max(0,min(1,(abs(v.co.x)-.16)/.10))
   ob.vertex_groups['chest'].add([v.index],1-weight,'REPLACE');ob.vertex_groups['upper_arm.'+side].add([v.index],weight,'REPLACE')
 return ob
for side,sgn in [('L',1),('R',-1)]:
 shoulder_patch('Jacket • continuous shoulder yoke',side,sgn,leather)
 shoulder_patch('Shoulder • angular layered protector',side,sgn,armor,True)
# Double-row jacket tailoring and zipper. Project onto the refined surface.
for front in [True,False]:
 for s in [-1,1]:
  seam('Jacket princess seam',[(s*.07,1.08),(s*.09,1.18),(s*.10,1.28),(s*.15,1.38),(s*.13,1.43)],front,leather,.0013)
  seam('Jacket double topstitch',[(s*.076,1.08),(s*.096,1.18),(s*.106,1.28),(s*.156,1.38)],front)
  seam('Chest panel piping',[(s*.018,1.315),(s*.07,1.316),(s*.14,1.32),(s*.185,1.34)],front,red,.0014)
  seam('Torso hem stitch',[(s*.015,1.1),(s*.07,1.101),(s*.135,1.108)],front)
seam('Main zip tape',[(-.006,1.085),(-.006,1.44),(-.006,1.5)],True,rubber,.003,False)
seam('Main zip tape',[(.006,1.085),(.006,1.44),(.006,1.5)],True,rubber,.003,False)
for i in range(91):
 z=1.085+i*.0045;p=projected((-.002 if i%2 else .002),z);box('Zipper • interlocking nickel tooth',p,(.005,.0022,.0018),metal,.0004)
p=projected(0,1.465);box('Zipper • slider',p,(.012,.006,.017),blackmetal,.002)
tube('Zipper • pull tab',[p+Vector((-.004,-.005,-.005)),p+Vector((-.004,-.008,-.026)),p+Vector((.004,-.008,-.026)),p+Vector((.004,-.005,-.005))],.0015,metal)
print('Tailoring and main zip authored',flush=True)
# Two chest vent welts and precise pocket pulls, with sewn end stops.
for s in [-1,1]:
 seam('Jacket vent welt',[(s*.055,1.405),(s*.14,1.38)],True,rubber,.0022,False)
 for i in range(17):
  x=s*(.058+i*.0047);z=1.405-(abs(x)-.055)*.294;p=projected(x,z);box('Vent zip • teeth',p,(.002,.002,.0035),blackmetal,.0003)
# Belt leather grain, stitched edges and loops follow pelvis unchanged.
for z in [1.017,1.047]:
 pts=[projected(.15*math.sin(t*math.tau/80),z,math.cos(t*math.tau/80)>=0,.002) for t in range(81)]
 # Split front/back surface projection at sides avoids cross-body shortcuts.
 for front in [True,False]:seam('Belt saddle stitching',[(-.145,z),(-.075,z),(0,z),(.075,z),(.145,z)],front,r=.00065,stitch=False)
for s in [-1,1]:
 for x in [.073,.125]:box('Belt • reinforced keeper',projected(s*x,1.031),( .011,.009,.044),leather,.002,'pelvis')
 for i in range(4):ellipsoid('Belt • punched hole',projected(s*(.04+i*.013),1.032,True,.0027),(.0015,.001,.0015),rubber,'pelvis',12,6)
# Armor vent channels, rivets, boot straps and flexible bellows.
for s,side in [(1,'L'),(-1,'R')]:
 # Source neutral arms extend along X. All details are placed in that bind frame.
 for i in range(5):
  x=s*(.263+i*.016);z=1.475-(i*.004)
  seam('Shoulder armor • recessed channel',[(x,1.451),(x,z)],True,rubber,.0014,False)
 for x,z in [(s*.245,1.469),(s*.315,1.449)]:ellipsoid('Shoulder armor • titanium rivet',projected(x,z,True,.004),(.003,.002,.003),metal,'upper_arm.'+side,12,6)
 for i in range(7):
  x=s*(.47+i*.007)
  pts=[Vector((x,.045*math.sin(a),1.425+.046*math.cos(a))) for a in [j*math.pi/14 for j in range(15)]]
  tube('Elbow • accordion stretch rib',pts,.0016,leather)
 for i in range(6):
  x=s*(.57+i*.013)
  seam('Forearm • ribbed impact channel',[(x,1.40),(x,1.45)],True,rubber,.0012,False)
 # Gauntlet cuff seam and closure tab.
 for x in [.687,.711]:
  pts=[(s*x,.036*math.sin(j*math.tau/32),1.425+.036*math.cos(j*math.tau/32)) for j in range(33)]
  tube('Glove • cuff stitching',pts,.0007,thread,'forearm.'+side)
 box('Glove • gauntlet closure', (s*.70,-.038,1.425),(.027,.008,.038),leather,.003,'forearm.'+side)
 box('Glove • closure hardwear',(s*.704,-.044,1.426),(.014,.003,.012),blackmetal,.001,'forearm.'+side)
 # Knuckle protectors follow source hand; no new physical fingers.
 for i in range(4):
  y=-.033+i*.021
  ellipsoid('Glove • carbon knuckle cap',(s*.786,y,1.453),(.012,.009,.007),armor,'hand.'+side)
  for j in range(2):ellipsoid('Glove • knuckle vent',(s*(.782+j*.007),y,1.459),(.0015,.003,.001),rubber,'hand.'+side,12,6)
 for x in [.823,.845]:
  for y in [-.032,-.011,.010,.031]:
   ellipsoid('Glove • finger impact rib',(s*x,y,1.443),(.005,.007,.003),leather,'hand.'+side,12,6)
 # Legs follow original anatomy and existing material boundary.
 for front in [True,False]:
  for dx in [-.045,.045]:
   seam('Trouser • fitted double seam',[(s*(.113+dx),.94),(s*(.13+dx),.82),(s*(.133+dx),.70)],front,leather,.0011)
   seam('Trouser • topstitch',[(s*(.117+dx),.94),(s*(.134+dx),.82),(s*(.137+dx),.70)],front)
 for i in range(6):
  z=.655+i*.008
  seam('Knee • stretch bellows',[(s*.085,z),(s*.135,z-.004),(s*.179,z)],True,leather,.0014,False)
 for dx in [-.031,.031]:
  x=s*(.134+dx)
  seam('Knee armor • contour channel',[(x,.548),(x,.57),(x,.602)],True,rubber,.0014,False)
 for dx in [-.036,.036]:
  ellipsoid('Knee armor • flush fastener',projected(s*(.134+dx),.586,True,.003),(.0028,.0018,.0028),metal,None,12,6)
 for z in [.242,.326]:
  seam('Boot • wrap strap',[ (s*.085,z),(s*.14,z-.008),(s*.193,z)],True,leather,.004,False)
  box('Boot • clasp surround',projected(s*.181,z,True,.004),(.017,.007,.017),blackmetal,.002,'shin.'+side)
  box('Boot • brushed clasp',projected(s*.181,z,True,.008),(.011,.004,.008),metal,.001,'shin.'+side)
 for i in range(6):
  z=.142+i*.007
  seam('Boot • ankle flex bellows',[(s*.097,z),(s*.14,z-.003),(s*.18,z)],True,rubber,.0017,False)
 for front in [True,False]:
  seam('Boot • shaft stitching',[(s*.102,.18),(s*.10,.25),(s*.1,.35)],front,thread,.0006)
 # Sole tread blocks reside on the visual foot only.
 for i in range(10):
  y=-.197+i*.027
  for dx in [-.045,.045]:box('Boot • molded sole lug',(s*.14+dx,y,.022),(.025,.017,.014),rubber,.002,'foot.'+side)
print('Gloves, legs, armor and boots authored',flush=True)
# Helmet hardware and curved perimeter seals, unchanged head bind.
for z in [1.642,1.731]:
 pts=[]
 for i in range(49):
  a=-1.38+i/48*2.76
  x=.151*math.sin(a);y=-.161*math.cos(a)
  pts.append((x,y,z))
 tube('Helmet • visor rolled gasket',pts,.0017,rubber,'head')
for s in [-1,1]:
 ellipsoid('Helmet • visor pivot bezel',(s*.148,-.020,1.695),(.004,.015,.015),blackmetal,'head',24,12)
 ellipsoid('Helmet • pivot fastener',(s*.152,-.020,1.695),(.002,.005,.005),metal,'head',16,8)
 tube('Helmet • pivot screw slot',[(s*.154,-.023,1.695),(s*.154,-.017,1.695)],.0007,rubber,'head')
 for i in range(4):
  x=s*(.022+i*.009)
  p=projected(x,1.575,True,.002)
  box('Helmet • chin vent louver',p,(.005,.003,.013),blackmetal,.001,'head')
 for i in range(3):
  x=s*(.045+i*.008)
  seam('Helmet • crown intake',[(x,1.786),(x,1.805)],True,rubber,.0017,False)
# Restrained rear construction; the unseen back is not invented as external body armor.
for i in range(4):
 z=1.19+i*.038
 seam('Back • inset protective quilting',[(-.037,z),(0,z+.005),(.037,z)],False,leather,.0011,False)
# Normalize all original and transferred weights; preserve all source matrices exactly.
for obj in objects:
 for v in obj.data.vertices:
  total=sum(g.weight for g in v.groups)
  assert total>0,(obj.name,v.index)
  for g in list(v.groups):obj.vertex_groups[g.group].add([v.index],g.weight/total,'REPLACE')
assert original_bones=={b.name:[list(row) for row in b.matrix_local] for b in rig.data.bones}
# Join material-sharing detail into one skinned model: production draw calls are bounded by materials.
bpy.ops.object.select_all(action='DESELECT')
for ob in objects:ob.select_set(True)
bpy.context.view_layer.objects.active=body;bpy.ops.object.join()
body.name='RoadDash_MenuRider_Detailed_LOD0'
# Preserve the exact original skin rig; install matching contact morph targets.
import sys
sys.path.insert(0,str(ROOT/'tools'))
from authoring_hands import install
install(body,rig,refine=False)
body['source']='Original project rider + original mesh detail; menu references are visual design evidence only.'
body['scope']='Art review candidate. Existing source/runtime defaults and all simulation data are unchanged.'
# Pack images into the editable source and GLB, while retaining texture files.
for im in bpy.data.images:
 if im.source=='FILE' and im.filepath:im.pack()
# Portable baked albedo/normal/roughness maps are embedded in the exported GLB.
bpy.ops.object.select_all(action='DESELECT');body.select_set(True);rig.select_set(True)
bpy.context.view_layer.objects.active=body
bpy.ops.export_scene.gltf(filepath=str(OUT/'menu-rider-detailed.glb'),export_format='GLB',use_selection=True,export_yup=True,export_animations=False,export_skins=True,export_morph=True,export_extras=True)
# Review scene, with non-exported floor, studio lights and repeatable cameras.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.samples=32;scene.cycles.use_denoising=True
scene.world=bpy.data.worlds.new('Neutral studio');scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.22,.25,.30,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.35
scene.view_settings.view_transform='AgX'
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,.005));floor=bpy.context.object;floor.name='Review only • ground';floor.data.materials.append(material('Review warm charcoal',(.045,.05,.06),.8))
for name,loc,power,size,color in [('Warm key',(-2.8,-3.5,4.2),450,3.0,(1,.84,.70)),('Cool fill',(2,-1,2.4),180,2.4,(.7,.82,1)),('Rear strip',(0,2.2,3.0),480,2.5,(.8,.9,1)),('Visor reflection',(0,-4,2.8),120,1.5,(1,1,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);l=bpy.context.object;l.name='Review only • '+name;l.data.energy=power;l.data.shape='RECTANGLE';l.data.size=size;l.data.size_y=size*.6;l.data.color=color;l.rotation_euler=(Vector((0,0,1.05))-l.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add();camera=bpy.context.object;camera.name='Review camera';scene.camera=camera;camera.data.type='ORTHO';camera.data.lens=70
scene.render.resolution_percentage=100

def stand():
 for key in body.data.shape_keys.key_blocks:
  if key.name.startswith('Context_'):key.value=.12 if 'Grip' in key.name else 0
 for p in rig.pose.bones:p.matrix_basis=Matrix.Identity(4)
 for side,s in [('L',1),('R',-1)]:
  for name,axis,angle in [('upper_arm.'+side,(0,1,0),s*math.radians(72)),('forearm.'+side,(0,0,1),s*math.radians(-7))]:
   b=rig.data.bones[name].matrix_local.to_quaternion();rig.pose.bones[name].rotation_quaternion=b.inverted()@Quaternion(axis,angle)@b
 bpy.context.view_layer.update()

def render(name,loc,target,scale,width=1100,height=1400):
 camera.location=loc;camera.rotation_euler=(Vector(target)-camera.location).to_track_quat('-Z','Y').to_euler();camera.data.ortho_scale=scale
 scene.render.resolution_x=width;scene.render.resolution_y=height;scene.render.filepath=str(REVIEW/(name+'.png'));bpy.ops.render.render(write_still=True)
stand()
camera.location=(2.5,-4,1.7);camera.rotation_euler=(Vector((0,0,.94))-camera.location).to_track_quat('-Z','Y').to_euler();camera.data.ortho_scale=2.03
scene.render.resolution_x=1100;scene.render.resolution_y=1400
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'menu-rider-detailed.blend'))
render('hero',(2.5,-4,1.7),(0,0,.94),2.03)
render('front',(0,-4,1.08),(0,0,.94),2.03)
render('back',(0,4,1.08),(0,0,.94),2.03)
render('side',(4,0,1.08),(0,0,.94),2.03)
render('helmet-jacket',(1.7,-4,2.1),(0,0,1.48),.86,1400,1400)
render('boots-gloves',(2,-4,1.15),(0,0,.40),.93,1400,1400)
# Also show actual source seated pose to expose deformation, not just a neutral beauty shot.
pose=json.loads((ROOT/'art/source/seated-0003.json').read_text());rig.matrix_basis=Matrix(pose['rig_matrix'])
for name,rows in pose['bone_basis'].items():rig.pose.bones[name].matrix_basis=Matrix(rows)
for key in body.data.shape_keys.key_blocks:
 if key.name.startswith('Context_'):key.value=.8 if 'Grip' in key.name else 0
bpy.context.view_layer.update();render('seated-deformation',(2.6,-3.5,1.7),(0,-.05,1.0),1.9)
rig.matrix_basis=Matrix.Identity(4);stand()
mesh=body.data;mesh.calc_loop_triangles()
report=dict(version=1,source='art/source/rider.glb',source_sha256=hashlib.sha256((ROOT/'art/source/rider.glb').read_bytes()).hexdigest(),blender=bpy.app.version_string,vertices=len(mesh.vertices),triangles=len(mesh.loop_triangles),materials=len(mesh.materials),bones=len(rig.data.bones),bind_matrices_unchanged=True,physics_changed=False,live_runtime_changed=False,detail_components=counts,morphs=[k.name for k in mesh.shape_keys.key_blocks],limitations=['Artist/user acceptance pending','No live game replacement; GLB candidate only','No production LOD or full-field performance acceptance','Production deformation and native material/LOD review remain open'],references=[f'docs/ui/generated/screens/{n}.png' for n in ['main','riders','splash','loading','won','lost','wrecked','busted']])
(OUT/'manifest.json').write_text(json.dumps(report,indent=2)+'\n')
print('DETAILED_RIDER_REPORT',json.dumps(report),flush=True)
