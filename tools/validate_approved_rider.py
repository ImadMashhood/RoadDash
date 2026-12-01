"""Reload the portable rider, validate rig/skin/materials, and render actual GLB poses.
Run with Blender 4.5 LTS --background --python tools/validate_approved_rider.py.
This is authoring validation, not a gameplay or physics acceptance test.
"""
import bpy
from bpy_extras.object_utils import world_to_camera_view
import hashlib
import json
import math
import pathlib
import struct
import sys
from mathutils import Matrix, Quaternion, Vector

ROOT = pathlib.Path(__file__).resolve().parents[1]
faceted = '--faceted' in sys.argv
pixal = '--pixal' in sys.argv
if pixal:
    sys.path.insert(0, str(ROOT / 'tools'))
    from pixal_rider_pose import ARM_LANDMARKS, apply_seated, stock_seated_matrices
seated_pose = json.loads((ROOT / 'art/source/seated-0003.json').read_text())
generated = faceted or pixal or '--hunyuan' in sys.argv
asset = 'rider' if generated else 'approved-rider'
OUT = ROOT / ('art/hunyuan-rider-faceted' if faceted else 'art/hunyuan-rider' if generated else 'art/approved-rider')
REVIEW = ROOT / ('docs/testing/hunyuan-rider-faceted' if faceted else 'docs/testing/hunyuan-rider' if generated else 'docs/testing/approved-rider')
standing_fit = '--standing-fit' in sys.argv
underarm_fit = '--underarm-fit' in sys.argv
arm_alignment = '--arm-alignment' in sys.argv or underarm_fit or standing_fit or pixal
shoulder_pivot = '--shoulder-pivot' in sys.argv or arm_alignment
if pixal:
    OUT = ROOT / 'art/pixal3d-rider'
    REVIEW = ROOT / 'docs/testing/pixal3d-rider'
elif shoulder_pivot:
    assert generated and not faceted
    candidate = 'standing-fit' if standing_fit else 'underarm-fit' if underarm_fit else 'arm-alignment' if arm_alignment else 'shoulder-pivot'
    OUT /= candidate
    REVIEW /= candidate
REVIEW.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(ROOT / 'art/source/rider.glb'))
source_rig = next(o for o in bpy.context.scene.objects if o.type == 'ARMATURE')
source = {b.name: b.matrix_local.copy() for b in source_rig.data.bones}
stock_seated = stock_seated_matrices(source_rig, seated_pose) if pixal else None
# Retain the studio, remove the source authoring skin, then import the actual export.
bpy.ops.wm.open_mainfile(filepath=str(OUT / (asset + '.blend')))
old = next(o for o in bpy.context.scene.objects if o.type == 'ARMATURE')
standing_basis = {bone.name: bone.matrix_basis.copy() for bone in old.pose.bones}
for obj in list(old.children_recursive):
    bpy.data.objects.remove(obj, do_unlink=True)
bpy.data.objects.remove(old, do_unlink=True)
bpy.ops.import_scene.gltf(filepath=str(OUT / (asset + '.glb')))
rig = next(o for o in bpy.context.scene.objects if o.type == 'ARMATURE')
body = next(o for o in rig.children_recursive if o.type == 'MESH')
assert set(source) == {b.name for b in rig.data.bones}
moved_bones = {'upper_arm.L', 'upper_arm.R'} if shoulder_pivot else set()
if arm_alignment:
    moved_bones.update(f'{part}.{side}' for part in ('forearm', 'hand') for side in ('L', 'R'))
error = max(abs(source[b.name][i][j] - b.matrix_local[i][j])
            for b in rig.data.bones if b.name not in moved_bones for i in range(4) for j in range(4))
assert error < 1e-5, error
for name, sign in [('upper_arm.L', 1), ('upper_arm.R', -1)]:
    if shoulder_pivot and not pixal:
        head = rig.data.bones[name].head_local
        assert abs(head.x - sign * .17) < 1e-5 and abs(head.z - 1.47) < 1e-5
        assert abs(head.y - source[name].translation.y) < 1e-5
if pixal:
    for side, sign in [('L',1),('R',-1)]:
        for part, (x, y, z) in ARM_LANDMARKS.items():
            name = f'{part}.{side}'
            assert (rig.data.bones[name].head_local - Vector((sign*x, y, z))).length < 1e-5
elif arm_alignment:
    for side in ('L', 'R'):
        for part, y, z in [('forearm', .035, 1.456), ('hand', .004, 1.438)]:
            name = f'{part}.{side}'
            head = rig.data.bones[name].head_local
            assert abs(head.x - source[name].translation.x) < 1e-5
            assert abs(head.y - y) < 1e-5 and abs(head.z - z) < 1e-5
for v in body.data.vertices:
    assert all(math.isfinite(x) for x in v.co)
    assert abs(sum(g.weight for g in v.groups) - 1) < 1e-4
keys = [k.name for k in body.data.shape_keys.key_blocks]
for side in ['L', 'R']:
    for mode in ['Grip', 'Fist']:
        assert 'Context_' + mode + '.' + side in keys
body.data.calc_loop_triangles()
raw = (OUT / (asset + '.glb')).read_bytes()
length = struct.unpack_from('<I', raw, 12)[0]
doc = json.loads(raw[20:20 + length])
assert len(doc['skins']) == 1
assert len(doc['materials']) == 1
images = doc.get('images', [])
assert len(images) == (1 if generated else 2)
assert all('bufferView' in image for image in images)
assert all('JOINTS_0' in p['attributes'] and 'WEIGHTS_0' in p['attributes']
           and 'TEXCOORD_0' in p['attributes']
           for m in doc['meshes'] for p in m['primitives'])
assert sum(len(m['primitives']) for m in doc['meshes']) == 1
assert not doc.get('animations')
scene = bpy.context.scene
camera = scene.camera
scene.cycles.samples = 12 if generated or '--fit-check' in sys.argv else 40
pose_checks = {}

def reset():
    rig.matrix_basis = Matrix.Identity(4)
    for bone in rig.pose.bones:
        bone.matrix_basis = Matrix.Identity(4)
    for key in body.data.shape_keys.key_blocks:
        key.value = 0


def standing():
    reset()
    if standing_fit or pixal:
        for name, matrix in standing_basis.items():
            rig.pose.bones[name].matrix_basis = matrix
        if standing_fit:
            body.data.shape_keys.key_blocks["Arms_Down_Corrective"].value = 1.0
        return
    for side, sign in [('L', 1), ('R', -1)]:
        for name, axis, angle in [('upper_arm.' + side, (0, 1, 0), sign * math.radians(80)),
                                  ('forearm.' + side, (0, 0, 1), sign * math.radians(-6))]:
            basis = rig.data.bones[name].matrix_local.to_quaternion()
            rig.pose.bones[name].rotation_quaternion = basis.inverted() @ Quaternion(axis, angle) @ basis
            if name.startswith('upper_arm'):
                rig.pose.bones[name].location = basis.inverted() @ Vector((-sign * .05, 0, 0))


def render(name, loc, target=(0, 0, .91), scale=1.96, width=900, height=1400):
    bpy.context.view_layer.update()
    evaluated = body.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = evaluated.to_mesh()
    assert all(all(math.isfinite(c) for c in v.co) for v in mesh.vertices)
    bounds = [(min(v.co[i] for v in mesh.vertices), max(v.co[i] for v in mesh.vertices)) for i in range(3)]
    assert max(hi - lo for lo, hi in bounds) < 2.6, bounds
    pose_checks[name] = {'finite_vertices': len(mesh.vertices), 'bounds_m': bounds}
    evaluated.to_mesh_clear()
    camera.location = loc
    camera.rotation_euler = (Vector(target) - camera.location).to_track_quat('-Z', 'Y').to_euler()
    camera.data.ortho_scale = scale
    scene.render.resolution_x = width * 2 // 3 if generated else width
    scene.render.resolution_y = height * 2 // 3 if generated else height
    if '--fit-check' in sys.argv and name not in ['t-pose', 'seated']:
        return
    scene.render.filepath = str(REVIEW / (name + '.png'))
    bpy.ops.render.render(write_still=True)

standing()
for name, loc in [('front', (0, -5, 1.35)), ('angle', (2.5, -4.33, 1.35)),
                  ('back', (0, 5, 1.35)), ('side', (5, 0, 1.35))]:
    render(name, loc)
reset()
render('t-pose', (0, -5, 1.35), width=1500)
if shoulder_pivot:
    def project(point):
        projected = world_to_camera_view(scene, camera, rig.matrix_world @ point)
        return [projected.x, 1 - projected.y]

    pivots = {
        name: {
            'original': project(source[name].translation),
            'corrected': project(rig.data.bones[name].head_local),
        }
        for name in sorted(moved_bones)
    }
    (REVIEW / 'pivot-overlay.json').write_text(json.dumps(pivots, indent=2) + '\n')

pose = seated_pose
grip_errors = {}
if pixal:
    grip_errors = apply_seated(rig, pose, stock_seated)
    assert all(error < .003 for error in grip_errors.values()), grip_errors
    print("Pixal seated wrist errors:", grip_errors, flush=True)
else:
    rig.matrix_basis = Matrix(pose['rig_matrix'])
    for name, rows in pose['bone_basis'].items():
        basis = Matrix(rows)
        if name in moved_bones:
            rotation = rig.data.bones[name].matrix_local.to_quaternion()
            axis_change = (rotation.inverted() @ source[name].to_quaternion()).to_matrix().to_4x4()
            basis = axis_change @ basis @ axis_change.inverted()
        rig.pose.bones[name].matrix_basis = basis
for side in ['L', 'R']:
    body.data.shape_keys.key_blocks['Context_Grip.' + side].value = 0 if pixal else 1
render('seated', (2.6, -3.5, 1.7), target=(0, -.05, 1), scale=1.9)
if standing_fit:
    standing()
    for bone in rig.pose.bones:
        bone.matrix_basis = Matrix.Identity(4).lerp(bone.matrix_basis, .5)
    body.data.shape_keys.key_blocks['Arms_Down_Corrective'].value = .5
    render('arms-mid', (0, -5, 1.35), width=1500)
standing()
for side in ['L', 'R']:
    body.data.shape_keys.key_blocks['Context_Fist.' + side].value = 1
render('fists', (1, -5, 1.0), target=(0, -.03, .88), scale=.85, width=1200, height=900)
if faceted:
    textured = body.data.materials[0]
    clay = bpy.data.materials.new('Untextured geometry check')
    clay.diffuse_color = (.27,.33,.40,1)
    body.data.materials[0] = clay
    standing()
    render('geometry-front', (0,-5,1.35))
    render('geometry-angle', (2.5,-4.33,1.35))
    body.data.materials[0] = textured
report = {
    'blender': bpy.app.version_string, 'actual_glb_reloaded': True,
    'source_bind_matrices_max_error': error, 'bones': len(source),
    'triangles': len(body.data.loop_triangles), 'exported_vertices': len(body.data.vertices),
    'materials': len(doc['materials']), 'primitives': 1, 'embedded_textures': len(images),
    'morphs': keys, 'bad_weights': 0, 'pose_checks': pose_checks,
    'glb_sha256': hashlib.sha256(raw).hexdigest(),
    'limitations': ['User likeness approval pending', 'Native integration and contact/LOD review pending',
                    'No physics or runtime performance claim from authoring renders'],
}
if pixal:
    report['seated_wrist_target_error_m'] = grip_errors
(REVIEW / 'validation.json').write_text(json.dumps(report, indent=2) + '\n')
print('APPROVED_RIDER_VALIDATION', json.dumps(report), flush=True)
