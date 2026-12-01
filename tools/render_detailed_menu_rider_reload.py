"""Render the actual exported GLB in the saved authoring studio, without source meshes."""
import bpy,math,pathlib
from mathutils import Vector,Quaternion,Matrix
ROOT=pathlib.Path(__file__).resolve().parents[1];OUT=ROOT/'art/detailed-rider'
bpy.ops.wm.open_mainfile(filepath=str(OUT/'menu-rider-detailed.blend'))
old=next(o for o in bpy.context.scene.objects if o.type=='ARMATURE')
for o in list(old.children_recursive):bpy.data.objects.remove(o,do_unlink=True)
bpy.data.objects.remove(old,do_unlink=True)
bpy.ops.import_scene.gltf(filepath=str(OUT/'menu-rider-detailed.glb'))
rig=next(o for o in bpy.context.scene.objects if o.type=='ARMATURE')
for side,s in [('L',1),('R',-1)]:
 for name,axis,angle in [('upper_arm.'+side,(0,1,0),s*math.radians(72)),('forearm.'+side,(0,0,1),s*math.radians(-7))]:
  b=rig.data.bones[name].matrix_local.to_quaternion();rig.pose.bones[name].rotation_quaternion=b.inverted()@Quaternion(axis,angle)@b
mesh=next(o for o in bpy.context.scene.objects if o.type=='MESH' and o.data.shape_keys)
for key in mesh.data.shape_keys.key_blocks:
 if key.name.startswith('Context_'):key.value=.12 if 'Grip' in key.name else 0
scene=bpy.context.scene;c=scene.camera;c.location=(2.5,-4,1.7);c.rotation_euler=(Vector((0,0,.94))-c.location).to_track_quat('-Z','Y').to_euler();c.data.ortho_scale=2.03
scene.render.resolution_x=1100;scene.render.resolution_y=1400;scene.render.resolution_percentage=100
scene.render.filepath=str(ROOT/'docs/testing/detailed-menu-rider/runtime-glb-reload.png');bpy.ops.render.render(write_still=True)
