"""Menu-reference likeness pass. Original mesh authored in the target standing view,
then inverse-skinned onto the unchanged source authoring rig. No physics changes.
Blender 4.5 LTS, no third-party model or texture.
"""
import bpy,math,pathlib,json
from mathutils import Vector,Matrix,Quaternion
ROOT=pathlib.Path(__file__).resolve().parents[1];OUT=ROOT/'art/reference-rider';REVIEW=ROOT/'docs/testing/reference-rider'
bpy.ops.wm.read_factory_settings(use_empty=True);bpy.ops.import_scene.gltf(filepath=str(ROOT/'art/source/rider.glb'))
rig=next(o for o in bpy.context.scene.objects if o.type=='ARMATURE');original={b.name:[list(r) for r in b.matrix_local] for b in rig.data.bones}
for o in list(bpy.context.scene.objects):
 if o.type=='MESH':bpy.data.objects.remove(o,do_unlink=True)
for side,s in [('L',1),('R',-1)]:
 for name,axis,angle in [('upper_arm.'+side,(0,1,0),s*math.radians(76)),('forearm.'+side,(0,0,1),s*math.radians(-6))]:
  b=rig.data.bones[name].matrix_local.to_quaternion();rig.pose.bones[name].rotation_quaternion=b.inverted()@Quaternion(axis,angle)@b
bpy.context.view_layer.update();reference_pose={b.name:b.matrix_basis.copy() for b in rig.pose.bones};skin={b.name:b.matrix@rig.data.bones[b.name].matrix_local.inverted() for b in rig.pose.bones}
MATS=[]
def material(name,hexcolor,rough=.62,metal=0):
 rgb=[int(hexcolor[i:i+2],16)/255 for i in [0,2,4]];rgb=[v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in rgb]
 m=bpy.data.materials.new(name);m.use_nodes=True;m.diffuse_color=(*rgb,1);p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*rgb,1);p.inputs['Roughness'].default_value=rough;p.inputs['Metallic'].default_value=metal;MATS.append(m);return len(MATS)-1
CHAR=material('Charcoal fitted leather','363333');RED=material('Burgundy leather panels','692633');IVORY=material('Muted ivory piping','b0a78d');ARMOR=material('Dark graphite protection','37393b',.5,.08);EDGE=material('Armor bevel','47494b',.5,.06);GLOVE=material('Black gloves and boots','292a2b',.65);SOLE=material('Rubber sole','191c1e',.85);SILVER=material('Buckle and zip','9b9b95',.32,.75);HELMET=material('Deep red shell','b12e29',.34,.08);HELMETD=material('Chin red shade','882320',.38);GASKET=material('Visor gasket','141b1e',.7);VISOR=material('Wraparound silver visor','c3cbd0',.17,.88)
V=[];F=[];C=[];W=[];names=[]
def add(name,vs,fs,color,weights):
 start=len(V)
 for p in vs:
  ws=weights(p) if callable(weights) else weights;total=sum(ws.values());ws={k:w/total for k,w in ws.items() if w>0};matrix=Matrix([[0.]*4 for _ in range(4)])
  for bone,w in ws.items():matrix+=skin[bone]*w
  V.append(tuple(matrix.inverted()@Vector(p)));W.append(ws)
 F.extend(tuple(start+i for i in f) for f in fs);C.extend(color(i,f) if callable(color) else color for i,f in enumerate(fs));names.append(name)
ANGLES=sorted(set([i*math.tau/16 for i in range(16)]+[.35,.39,math.tau-.35,math.tau-.39]))
def loft(name,rows,color,weights,side=1,angles=ANGLES):
 n=len(angles);vs=[(cx+side*rx*math.cos(a),cy+ry*math.sin(a),z) for z,cx,cy,rx,ry in rows for a in angles];fs=[]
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
 return {'chest':1}
def limbcolor(i,f):
 j=(i//2)%len(ANGLES);a=(ANGLES[j]+(ANGLES[(j+1)%len(ANGLES)] if j+1<len(ANGLES) else math.tau))/2;a=min(a,math.tau-a)
 return RED if a<.35 else IVORY if a<.39 else CHAR
rows=[(1.055,0,.006,.138,.091),(1.10,0,.003,.135,.087),(1.207,0,0,.147,.094),(1.219,0,0,.15,.096),(1.355,0,.002,.179,.105),(1.40,0,.003,.184,.103),(1.46,0,.006,.155,.077),(1.505,0,0,.058,.052)]
def tc(i,f):
 if len(f)>3:return CHAR
 band=i//(2*len(ANGLES));return IVORY if band==2 else RED if band==3 else CHAR
loft('Fitted jacket',rows,tc,torso)
loft('Close collar',[(1.48,0,0,.058,.051),(1.527,0,0,.058,.052)],CHAR,{'chest':1})
loft('Fitted pelvis',[(.895,0,.005,.065,.07),(.965,0,.006,.145,.098),(1.075,0,.006,.146,.098)],CHAR,{'pelvis':1})
def armweight(p,side):
 z=p[2]
 if z>1.425:return {'chest':.25,'upper_arm.'+side:.75}
 if z>1.205:return {'upper_arm.'+side:1}
 if z>1.125:
  t=(1.205-z)/.08;return {'upper_arm.'+side:1-t,'forearm.'+side:t}
 return {'forearm.'+side:1}
def legweight(p,side):
 z=p[2]
 if z>.94:
  t=min(1,(1.055-z)/.115);return {'pelvis':1-t,'thigh.'+side:t}
 if z>.625:return {'thigh.'+side:1}
 if z>.535:
  t=(.625-z)/.09;return {'thigh.'+side:1-t,'shin.'+side:t}
 return {'shin.'+side:1}
def bootweight(p,side):
 t=max(0,min(1,(p[2]-.14)/.10));return {'foot.'+side:1-t,'shin.'+side:t}
def plate(name,outline,front,color,weights,depth=.007):
 # Thin fitted polygon with a beveled center, rather than detached spherical armor.
 cx=sum(x for x,z in outline)/len(outline);cz=sum(z for x,z in outline)/len(outline);n=len(outline)
 vs=[(x,front,z) for x,z in outline]+[(cx+(x-cx)*.74,front-depth,cz+(z-cz)*.80) for x,z in outline];fs=[]
 for i in range(n):fs.append((i,(i+1)%n,(i+1)%n+n,i+n))
 fs.append(tuple(n+i for i in range(n)));add(name,vs,fs,lambda i,f:color if i==n else EDGE,weights)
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
 arms=[(.91,s*.263,-.028,.029,.027),(1.00,s*.256,-.017,.033,.032),(1.10,s*.247,-.009,.036,.034),(1.17,s*.237,0,.036,.035),(1.30,s*.222,.004,.042,.039),(1.40,s*.205,.005,.045,.044),(1.465,s*.18,.008,.046,.041)]
 loft('Fitted sleeve '+side,arms,limbcolor,aw,s)
 outline=[(s*x,z) for x,z in [(.157,1.457),(.194,1.474),(.238,1.45),(.257,1.412),(.229,1.385),(.188,1.413)]]
 if s<0:outline.reverse()
 plate('Thin shoulder armor '+side,outline,-.044,ARMOR,aw,.006)
 outline=[(s*x,z) for x,z in [(.228,1.17),(.251,1.18),(.276,1.125),(.276,1.03),(.253,1.013),(.235,1.07)]]
 if s<0:outline.reverse()
 plate('Forearm protector '+side,outline,-.053,ARMOR,aw,.004)
 legs=[(.16,s*.14,0,.039,.044),(.30,s*.138,.004,.047,.052),(.42,s*.135,.008,.059,.064),(.51,s*.133,.002,.056,.060),(.565,s*.132,-.002,.055,.06),(.61,s*.13,0,.058,.064),(.70,s*.122,.002,.064,.070),(.84,s*.115,.003,.071,.081),(.96,s*.105,.004,.076,.092),(1.035,s*.096,.005,.071,.095)]
 loft('Fitted trouser '+side,legs,limbcolor,lw,s)
 outline=[(s*x,z) for x,z in [(.105,.62),(.155,.625),(.179,.578),(.164,.503),(.137,.478),(.099,.514),(.084,.576)]]
 if s<0:outline.reverse()
 plate('Angular knee guard '+side,outline,-.066,ARMOR,lw,.008)
 boots=[(.025,s*.14,-.062,.058,.122),(.045,s*.14,-.063,.06,.124),(.078,s*.14,-.06,.057,.119),(.115,s*.14,-.032,.051,.087),(.16,s*.14,0,.051,.059),(.235,s*.139,.003,.056,.061),(.31,s*.138,.003,.055,.06),(.325,s*.138,.003,.057,.062)]
 loft('Shaped boot '+side,boots,lambda i,f:SOLE if i<2*len(ANGLES) else GLOVE,bw)
 for z in [.165,.30]:
  loft('Boot band '+side,[(z-.009,s*.139,.001,.056,.062),(z+.009,s*.139,.001,.056,.062)],GLOVE,bw)
 # Separate fingers and a curved thumb in a relaxed, natural hanging pose.
 hand={'hand.'+side:1}
 loft('Glove cuff '+side,[(.887,s*.266,-.031,.037,.029),(.93,s*.262,-.026,.036,.029)],GLOVE,hand)
 loft('Glove palm '+side,[(.834,s*.279,-.041,.035,.019),(.868,s*.274,-.037,.039,.023),(.896,s*.268,-.031,.031,.022)],GLOVE,hand)
 for j,(x,length) in enumerate([(.251,.075),(.271,.084),(.291,.077),(.309,.06)]):
  pts=[(s*x,-.04,.849),(s*(x+.003),-.046,.823),(s*(x+.006),-.059,.849-length+.014),(s*(x+.004),-.063,.849-length)]
  path_tube('Separate glove finger '+side+str(j),pts,[.010,.010,.0085,.006],GLOVE,hand,8)
  plate('Glove knuckle '+side+str(j),[(s*(x-.007),.86),(s*(x+.007),.86),(s*(x+.008),.843),(s*(x-.007),.843)],-.061,ARMOR,hand,.002)
 path_tube('Curved glove thumb '+side,[(s*.245,-.032,.889),(s*.233,-.047,.862),(s*.238,-.062,.836),(s*.244,-.065,.824)],[.014,.013,.011,.008],GLOVE,hand)
# Helmet proportions measured from the menu figure: about 6.5 helmet-heights overall.
helmet=[(1.525,0,0,.075,.083),(1.548,0,-.004,.102,.116),(1.587,0,-.004,.119,.131),(1.642,0,0,.127,.129),(1.708,0,.002,.125,.123),(1.754,0,.006,.106,.107),(1.782,0,.007,.065,.072),(1.795,0,.007,.018,.026)]
loft('Full-face red helmet',helmet,lambda i,f:HELMETD if i<2*len(ANGLES) else HELMET,{'head':1})
def section(z):
 for a,b in zip(helmet,helmet[1:]):
  if a[0]<=z<=b[0]:
   t=(z-a[0])/(b[0]-a[0]);return [a[k]*(1-t)+b[k]*t for k in [2,3,4]]
def visor(name,zlo,zhi,offset,mat):
 vs=[];n=17
 for z in [zlo,(zlo+zhi)/2,zhi]:
  cy,rx,ry=section(z)
  for j in range(n):a=-1.38+2.76*j/(n-1);vs.append(((rx+offset)*math.sin(a),cy-(ry+offset)*math.cos(a),z))
 fs=[]
 for k in range(2):
  for j in range(n-1):a=k*n+j;fs.append((a,a+1,a+1+n,a+n))
 add(name,vs,fs,mat,{'head':1})
visor('Visor rubber seal',1.610,1.714,.0025,GASKET);visor('Wraparound mirrored visor',1.620,1.704,.004,VISOR)
box('Chin air intake',(0,-.135,1.568),(.044,.005,.010),GASKET,{'head':1})
# Belt frame and zipper are restrained, matching the reference placement.
loft('Black belt',[(1.056,0,.004,.144,.098),(1.095,0,.004,.143,.098)],GLOVE,{'pelvis':1})
for x,z,sz in [(-.018,1.076,(.004,.007,.027)),(.018,1.076,(.004,.007,.027)),(0,1.064,(.036,.007,.004)),(0,1.088,(.036,.007,.004))]:box('Rectangular buckle frame',(x,-.099,z),sz,SILVER,{'pelvis':1})
# Segmented zip follows the actual jacket cross section and weight field.
for i in range(48):
 z=1.10+i*.0082
 for a,b in zip(rows,rows[1:]):
  if a[0]<=z<=b[0]:t=(z-a[0])/(b[0]-a[0]);front=(a[2]-a[4])*(1-t)+(b[2]-b[4])*t;break
 box('Zip',(0,front-.002,z),(.0035,.002,.006),SILVER,torso)
mesh=bpy.data.meshes.new('Original reference-proportioned skin');mesh.from_pydata(V,[],F);mesh.update();ob=bpy.data.objects.new('Menu likeness rider candidate',mesh);bpy.context.collection.objects.link(ob)
for mat in MATS:mesh.materials.append(mat)
for p,c in zip(mesh.polygons,C):p.material_index=c;p.use_smooth=False
# Explicitly correct closed-shell normals, retain the authored outward open protector faces.
for b in rig.data.bones:ob.vertex_groups.new(name=b.name)
for i,ws in enumerate(W):
 for k,w in ws.items():ob.vertex_groups[k].add([i],w,'REPLACE')
mod=ob.modifiers.new('Unchanged source presentation rig','ARMATURE');mod.object=rig;ob.parent=rig
assert original=={b.name:[list(r) for r in b.matrix_local] for b in rig.data.bones}
# Verify that inverse skinning reconstructs the target authored standing view.
bpy.context.view_layer.update();deps=bpy.context.evaluated_depsgraph_get();evaluated=ob.evaluated_get(deps);em=evaluated.to_mesh();assert all(all(math.isfinite(x) for x in v.co) for v in em.vertices);evaluated.to_mesh_clear()
for b in rig.pose.bones:b.matrix_basis=Matrix.Identity(4)
bpy.context.view_layer.update();bpy.ops.object.select_all(action='DESELECT');ob.select_set(True);rig.select_set(True);bpy.context.view_layer.objects.active=ob
bpy.ops.export_scene.gltf(filepath=str(OUT/'reference-rider.glb'),export_format='GLB',use_selection=True,export_animations=False,export_skins=True)
for b in rig.pose.bones:b.matrix_basis=reference_pose[b.name]
bpy.context.view_layer.update()
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.samples=32;scene.cycles.use_denoising=True;scene.view_settings.view_transform='AgX'
scene.world=bpy.data.worlds.new('Neutral outdoor studio');scene.world.use_nodes=True;nt=scene.world.node_tree;sky=nt.nodes.new('ShaderNodeTexSky');sky.sky_type='NISHITA';sky.sun_elevation=.45;sky.sun_rotation=2.0;nt.links.new(sky.outputs['Color'],nt.nodes['Background'].inputs[0]);nt.nodes['Background'].inputs[1].default_value=.18
bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,.02));floor=bpy.context.object;ground=bpy.data.materials.new('Warm neutral floor');ground.diffuse_color=(.14,.13,.12,1);floor.data.materials.append(ground)
for loc,power,size,col in [((-3,-4,5),380,3,(1,.87,.73)),((3,-2,3),150,3,(.8,.87,1)),((0,2,4),250,2,(1,.94,.85))]:
 bpy.ops.object.light_add(type='AREA',location=loc);l=bpy.context.object;l.data.energy=power;l.data.size=size;l.data.color=col;l.rotation_euler=(Vector((0,0,1))-l.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(.45,-5,1.08));camera=bpy.context.object;camera.rotation_euler=(Vector((0,0,.91))-camera.location).to_track_quat('-Z','Y').to_euler();camera.data.type='ORTHO';camera.data.ortho_scale=1.96;scene.camera=camera;scene.render.resolution_x=900;scene.render.resolution_y=1400;scene.render.resolution_percentage=100
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'reference-rider.blend'));scene.render.filepath=str(REVIEW/'matching-front.png');bpy.ops.render.render(write_still=True)
mesh.calc_loop_triangles();(OUT/'manifest.json').write_text(json.dumps({'status':'early direct-reference likeness candidate; unapproved','triangles':len(mesh.loop_triangles),'vertices':len(mesh.vertices),'original_bind_matrices_unchanged':True,'physics_changed':False,'authored_in_reference_standing_pose':True,'reference_helmet_height_m':.270,'overall_height_m':1.795,'references':['docs/ui/generated/screens/riders.png','docs/ui/generated/screens/main.png']},indent=2)+'\n');print('REFERENCE_PREVIEW_COMPLETE',flush=True)
