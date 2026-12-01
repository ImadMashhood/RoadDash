"""Move authoring shoulder pivots on the saved PR #67 rider."""
from pathlib import Path
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "output/hunyuan-rider/pr67-pivot-baseline"
standing_fit = "--standing-fit" in sys.argv
trim_underarms = "--underarm-fit" in sys.argv or standing_fit
fit_arms = "--arm-alignment" in sys.argv or trim_underarms or standing_fit
candidate = "standing-fit" if standing_fit else "underarm-fit" if trim_underarms else "arm-alignment" if fit_arms else "shoulder-pivot"
OUT = ROOT / "art/hunyuan-rider" / candidate
OUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(BASE / "rider.blend"))
rig = next(obj for obj in bpy.context.scene.objects if obj.type == "ARMATURE")
body = next(obj for obj in rig.children if obj.type == "MESH")
old_rest = {bone.name: bone.matrix_local.copy() for bone in rig.data.bones}
old_standing = {bone.name: bone.matrix_basis.copy() for bone in rig.pose.bones}
def skin_transforms():
    return [rig.pose.bones[group.name].matrix @ rig.data.bones[group.name].matrix_local.inverted()
            for group in body.vertex_groups]


old_skin = skin_transforms() if standing_fit else None
targets = {"upper_arm.L": (0.17, 1.47), "upper_arm.R": (-0.17, 1.47)}

bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
for name, (x, z) in targets.items():
    bone = rig.data.edit_bones[name]
    bone.use_connect = False
    bone.head.x = x
    bone.head.z = z
moved = set(targets)
if fit_arms:
    for side in ("L", "R"):
        upper, forearm, hand = (rig.data.edit_bones[f"{part}.{side}"]
                               for part in ("upper_arm", "forearm", "hand"))
        elbow = Vector((forearm.head.x, 0.035, 1.456))
        wrist = Vector((hand.head.x, 0.004, 1.438))
        forearm.use_connect = hand.use_connect = False
        upper.tail = forearm.head = elbow
        forearm.tail = wrist
        hand.tail += wrist - hand.head
        hand.head = wrist
        moved.update((forearm.name, hand.name))
bpy.ops.object.mode_set(mode="OBJECT")
for bone in rig.data.bones:
    if bone.name not in moved:
        assert max(abs(v) for row in (bone.matrix_local - old_rest[bone.name]) for v in row) < 1e-5, bone.name

def smoothstep(low, high, value):
    t = min(1.0, max(0.0, (value - low) / (high - low)))
    return t * t * (3.0 - 2.0 * t)


if standing_fit:
    body.shape_key_add(name="Arms_Down_Corrective", from_mix=False)

if trim_underarms:
    # Add local edge loops so the long triangles spanning the web can turn
    # into an armhole without dragging the torso side or leaving open faces.
    protected_height = 1.418
    keys = body.data.shape_keys.key_blocks
    protected = {tuple(v.co) for v in keys[0].data if v.co.z >= protected_height}
    editable = bmesh.new()
    editable.from_mesh(body.data)
    web_edges = []
    for edge in editable.edges:
        a, b = (v.co for v in edge.verts)
        middle = (a + b) / 2
        underarm_edge = (0.147 < abs(middle.x) < 0.41
                         and 1.22 < middle.z and max(a.z, b.z) < protected_height)
        shoulder_edge = (standing_fit and 0.16 < abs(middle.x) < 0.34
                         and min(a.z, b.z) > 1.37 and max(a.z, b.z) > 1.435)
        if a.x * b.x > 0 and (underarm_edge or shoulder_edge) and edge.calc_length() > 0.028:
            web_edges.append(edge)
    bmesh.ops.subdivide_edges(editable, edges=web_edges, cuts=2, use_grid_fill=True)
    bmesh.ops.triangulate(editable, faces=[face for face in editable.faces if len(face.verts) > 3])
    editable.to_mesh(body.data)
    editable.free()
    keys = body.data.shape_keys.key_blocks
    for vertex in body.data.vertices:
        x, _, z = keys[0].data[vertex.index].co
        span = abs(x)
        # Taper across the armhole and preserve the chest band and outer sleeve.
        region = smoothstep(0.148, 0.203, span) * (1.0 - smoothstep(0.34, 0.46, span))
        region *= smoothstep(1.16, 1.232, z)
        if region < 0.001 or z >= protected_height:
            continue
        # Bring only hanging material up to the underside of the sleeve.
        lift = region * max(0.0, 1.404 - z) * 0.95
        for key in keys:
            if key.name != "Arms_Down_Corrective":
                key.data[vertex.index].co.z += lift
    assert protected <= {tuple(v.co) for v in keys[0].data if v.co.z >= protected_height}
    print(f"Verified {len(protected)} vertices above the underside mask stayed fixed", flush=True)

if standing_fit:
    # Fit the shoulder's upper contour to the sleeve height using the
    # section's full vertical offset, with the armhole as the fixed boundary.
    coordinates = [point.co.copy() for point in keys[0].data]
    sections = [0.15 + index * 0.01 for index in range(26)]
    contours = {side: [1.42] * len(sections) for side in (-1, 1)}
    for edge in body.data.edges:
        a, b = (coordinates[index] for index in edge.vertices)
        if a.x * b.x <= 0:
            continue
        side = 1 if a.x > 0 else -1
        start, end = sorted((a, b), key=lambda point: abs(point.x))
        low, high = abs(start.x), abs(end.x)
        if high - low < 1e-6 or high < sections[0] or low > sections[-1]:
            continue
        for index, section in enumerate(sections):
            if low <= section <= high:
                z = start.z + (end.z - start.z) * (section - low) / (high - low)
                contours[side][index] = max(contours[side][index], z)
    for index, point in enumerate(coordinates):
        x, _, z = point
        span = abs(x)
        blend = smoothstep(0.154, 0.215, span) * (1.0 - smoothstep(0.31, 0.389, span))
        blend *= smoothstep(1.382, 1.436, z)
        if blend < 1e-5:
            continue
        position = (span - sections[0]) / 0.01
        slot = int(position)
        fraction = position - slot
        contour = contours[1 if x > 0 else -1]
        upper = contour[slot] * (1.0 - fraction) + contour[slot + 1] * fraction
        # The leading edge of the pad should meet the sleeve above the
        # underarm seam, even where the upper silhouette is already flat.
        pad_blend = smoothstep(0.158, 0.190, span) * (1.0 - smoothstep(0.248, 0.319, span))
        pad_blend *= smoothstep(1.378, 1.419, z) * (1.0 - smoothstep(1.438, 1.506, z))
        lift = min((1.511 - upper) * blend + 0.035 * pad_blend, max(0.0, 1.512 - z))
        for key in keys:
            if key.name != "Arms_Down_Corrective":
                key.data[index].co.z += lift

    # Round the stepped cap rim in the bind mesh. The corrective keeps the
    # original pad silhouette when the arms are down.
    neighbors = [[] for _ in coordinates]
    for edge in body.data.edges:
        a, b = edge.vertices
        neighbors[a].append(b)
        neighbors[b].append(a)
    pad_vertices = {}
    for index, point in enumerate(keys[0].data):
        x = point.co.x
        fade = smoothstep(0.154, 0.192, abs(x)) * (1.0 - smoothstep(0.289, 0.35, abs(x)))
        fade *= smoothstep(1.418, 1.457, coordinates[index].z)
        if fade > 0.001 and neighbors[index]:
            pad_vertices[index] = fade
    for _ in range(6):
        before = [point.co.copy() for point in keys[0].data]
        for index, fade in pad_vertices.items():
            center = sum((before[j] for j in neighbors[index]), Vector()) / len(neighbors[index])
            delta = (center - before[index]) * (0.52 * fade)
            delta.x *= 0.22
            for key in keys:
                if key.name != "Arms_Down_Corrective":
                    key.data[index].co += delta


def restore_standing():
    for bone in rig.pose.bones:
        basis = bone.bone.matrix_local.to_quaternion()
        axis_change = (basis.inverted() @ old_rest[bone.name].to_quaternion()).to_matrix().to_4x4()
        bone.matrix_basis = axis_change @ old_standing[bone.name] @ axis_change.inverted()
    bpy.context.view_layer.update()


if standing_fit:
    restore_standing()
    new_skin = skin_transforms()
    corrective = body.data.shape_keys.key_blocks["Arms_Down_Corrective"]
    maximum_error = 0.0
    for vertex in body.data.vertices:
        weights = {group.group: group.weight for group in vertex.groups}
        x, _, z = keys[0].data[vertex.index].co
        side = "L" if x > 0.0 else "R"
        clavicle = body.vertex_groups[f"clavicle.{side}"]
        upper_arm = body.vertex_groups[f"upper_arm.{side}"]
        blend = 0.96 * smoothstep(0.158, 0.216, abs(x)) * smoothstep(1.385, 1.44, z)
        original = weights.get(clavicle.index, 0.0)
        transfer = original * blend
        updated = weights.copy()
        if transfer > 1e-6:
            remaining = original - transfer
            updated[clavicle.index] = remaining
            updated[upper_arm.index] = weights.get(upper_arm.index, 0.0) + transfer
            updated = dict(sorted(updated.items(), key=lambda item: -item[1])[:4])
            total = sum(updated.values())
            updated = {index: weight / total for index, weight in updated.items()}
            for index in weights.keys() - updated.keys():
                body.vertex_groups[index].remove([vertex.index])
            for index, weight in updated.items():
                body.vertex_groups[index].add([vertex.index], weight, "REPLACE")
        initial = Matrix(((0, 0, 0, 0),) * 4)
        fitted = Matrix(((0, 0, 0, 0),) * 4)
        for index, weight in weights.items():
            initial += old_skin[index] * weight
        for index, weight in updated.items():
            fitted += new_skin[index] * weight
        point = corrective.data[vertex.index]
        target = initial @ point.co
        point.co = fitted.inverted() @ target
        maximum_error = max(maximum_error, (fitted @ point.co - target).length)
    assert maximum_error < 1e-5, maximum_error
    print(f"Maximum arms-down reconstruction error: {maximum_error:.8f} m", flush=True)

for bone in rig.pose.bones:
    bone.matrix_basis = Matrix.Identity(4)
bpy.context.view_layer.update()
bpy.ops.object.select_all(action="DESELECT")
rig.select_set(True)
body.select_set(True)
bpy.ops.export_scene.gltf(filepath=str(OUT / "rider.glb"), export_format="GLB",
                          use_selection=True, export_animations=False)

restore_standing()
if standing_fit:
    corrective.value = 1.0
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(OUT / "rider.blend"))
