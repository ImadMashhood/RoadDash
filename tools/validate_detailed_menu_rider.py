"""Blender round-trip: validate isolated menu rider's actual exported rig and skin."""
import bpy,json,math,hashlib,pathlib,struct
from mathutils import Matrix
ROOT=pathlib.Path(__file__).resolve().parents[1];OUT=ROOT/'art/detailed-rider';REVIEW=ROOT/'docs/testing/detailed-menu-rider'
def load(path):
 bpy.ops.wm.read_factory_settings(use_empty=True);bpy.ops.import_scene.gltf(filepath=str(path))
 rig=next(o for o in bpy.context.scene.objects if o.type=='ARMATURE')
 mesh=next(o for o in bpy.context.scene.objects if o.type=='MESH')
 return rig,mesh
rig,mesh=load(ROOT/'art/source/rider.glb')
source={b.name:b.matrix_local.copy() for b in rig.data.bones}
rig,mesh=load(OUT/'menu-rider-detailed.glb')
assert set(source)=={b.name for b in rig.data.bones}
error=max(abs(source[b.name][i][j]-b.matrix_local[i][j]) for b in rig.data.bones for i in range(4) for j in range(4));assert error<.00001,error
bad_weights=0
for v in mesh.data.vertices:
 assert all(math.isfinite(x) for x in v.co)
 total=sum(g.weight for g in v.groups)
 if abs(total-1)>.0001:bad_weights+=1
assert bad_weights==0,bad_weights
assert mesh.data.shape_keys is not None
keys=[k.name for k in mesh.data.shape_keys.key_blocks]
for side in ['L','R']:
 for mode in ['Grip','Fist']:assert 'Context_'+mode+'.'+side in keys
mesh.data.calc_loop_triangles();tris=len(mesh.data.loop_triangles)
assert tris>13896 and tris<150000,tris
raw=(OUT/'menu-rider-detailed.glb').read_bytes();n=struct.unpack_from('<I',raw,12)[0];doc=json.loads(raw[20:20+n])
assert len(doc.get('skins',[]))==1
assert all('bufferView' in i for i in doc['images'])
assert len(doc['images'])>=4
assert all('JOINTS_0' in p['attributes'] and 'WEIGHTS_0' in p['attributes'] for m in doc['meshes'] for p in m['primitives'])
assert not doc.get('animations'), 'Static source should not invent motion clips'
report={'blender':bpy.app.version_string,'actual_glb_reloaded':True,'bones':len(source),'max_bind_matrix_error':error,'bind_matrix_tolerance':1e-5,'finite_vertices':len(mesh.data.vertices),'bad_weight_totals':bad_weights,'triangles':tris,'materials':len(doc['materials']),'embedded_images':len(doc['images']),'morphs':keys,'all_primitives_skinned':True,'physics_payload':False,'glb_sha256':hashlib.sha256(raw).hexdigest()}
(REVIEW/'validation.json').write_text(json.dumps(report,indent=2)+'\n');print('VALIDATION',json.dumps(report),flush=True)
