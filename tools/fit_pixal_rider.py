"""Fit the T-pose-first Pixal3D rider to the local RoadDash authoring rig."""
from pathlib import Path
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector, geometry
from mathutils.bvhtree import BVHTree

sys.path.insert(0, str(Path(__file__).resolve().parent))
from pixal_rider_pose import ARM_LANDMARKS, arm_names, apply_standing

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "art/pixal3d-rider"
DONOR = ROOT / "art/hunyuan-rider"
OUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(DONOR / "arm-alignment/rider.blend"))
rig = next(obj for obj in bpy.context.scene.objects if obj.type == "ARMATURE")
donor = next(obj for obj in rig.children if obj.type == "MESH")
source = donor.data
source.calc_loop_triangles()
points = [vertex.co.copy() for vertex in source.vertices]
triangles = list(source.loop_triangles)
faces = [tuple(triangle.vertices) for triangle in triangles]
tree = BVHTree.FromPolygons(points, faces, all_triangles=True)
source_uv = [loop.uv.copy() for loop in source.uv_layers.active.data]
source_keys = source.shape_keys.key_blocks
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
for side, sign in (("L", 1), ("R", -1)):
    upper_arm, forearm, hand = (rig.data.edit_bones[name] for name in arm_names(side))
    for bone, (x, y, z) in zip((upper_arm, forearm, hand), ARM_LANDMARKS.values(), strict=True):
        bone.use_connect = False
        head = Vector((sign*x, y, z))
        bone.tail += head - bone.head
        bone.head = head
    upper_arm.tail = forearm.head
    forearm.tail = hand.head
bpy.ops.object.mode_set(mode="OBJECT")


bpy.ops.import_scene.gltf(filepath=str(ROOT / "output/pixal3d-rider/rider-reduced.glb"))
body = next(obj for obj in bpy.context.selected_objects if obj.type == "MESH")
body.name = "Pixal3D rider"
bpy.context.view_layer.objects.active = body
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
mesh = body.data
lower = [min(vertex.co[i] for vertex in mesh.vertices) for i in range(3)]
upper = [max(vertex.co[i] for vertex in mesh.vertices) for i in range(3)]
scale = 1.774 / (upper[2] - lower[2])
center = Vector([(a + b) / 2 for a, b in zip(lower, upper)])
for vertex in mesh.vertices:
    vertex.co = (vertex.co - center) * scale + Vector((0, 0.025, .912))
# Lower the raised pad ridge into the upper sleeve before remeshing.
for vertex in mesh.vertices:
    x, _, z = vertex.co
    span = abs(x)
    if .135 < span < .33 and 1.43 < z < 1.55:
        width = min(1.0, (span-.135)/.045, (.33-span)/.07)
        height = min(1.0, (z-1.43)/.04)
        vertex.co.z -= .019 * width * height

# Remove the scan's internal and non-manifold faces before collapsing edges.
mesh.remesh_voxel_size = .0045
bpy.ops.object.voxel_remesh()
mesh = body.data
# Replace the broken positive-X glove with the clean mirrored glove.
# Overlap the two closed cuffs slightly and fuse the join in the voxel pass.
source_hand = bmesh.new()
source_hand.from_mesh(mesh)
result = source_hand.copy()


def cut_cuff(editable, x):
    cut = bmesh.ops.bisect_plane(
        editable, geom=list(editable.verts) + list(editable.edges) + list(editable.faces),
        dist=.00001, plane_co=(x, 0, 0), plane_no=(1, 0, 0),
        clear_outer=True)
    boundary = [edge for edge in cut["geom_cut"] if isinstance(edge, bmesh.types.BMEdge)
                and edge.is_valid and edge.is_boundary]
    bmesh.ops.holes_fill(editable, edges=boundary, sides=0)


cut_cuff(source_hand, -.638)
cut_cuff(result, .662)
mirrored = {vertex: result.verts.new((-vertex.co.x, vertex.co.y, vertex.co.z))
            for vertex in source_hand.verts}
for face in source_hand.faces:
    result.faces.new([mirrored[vertex] for vertex in reversed(face.verts)])
bmesh.ops.recalc_face_normals(result, faces=list(result.faces))
result.to_mesh(mesh)
source_hand.free()
result.free()
mesh.remesh_voxel_size = .0045
bpy.ops.object.voxel_remesh()
mesh = body.data
mesh.calc_loop_triangles()
decimate = body.modifiers.new("Reduce scan topology", "DECIMATE")
decimate.ratio = min(1.0, 12000 / len(mesh.loop_triangles))
decimate.use_collapse_triangulate = True
bpy.ops.object.modifier_apply(modifier=decimate.name)
mesh = body.data
print(f"Reduced to {len(mesh.polygons)} faces", flush=True)
editable = bmesh.new()
editable.from_mesh(mesh)
remaining = set(editable.verts)
components = []
while remaining:
    pending = [remaining.pop()]
    component = []
    while pending:
        vertex = pending.pop()
        component.append(vertex)
        for edge in vertex.link_edges:
            other = edge.other_vert(vertex)
            if other in remaining:
                remaining.remove(other)
                pending.append(other)
    components.append(component)
main = max(components, key=len)
bmesh.ops.delete(editable, geom=[v for part in components if part is not main for v in part],
                 context="VERTS")
bmesh.ops.holes_fill(editable, edges=[edge for edge in editable.edges if edge.is_boundary], sides=12)
bmesh.ops.recalc_face_normals(editable, faces=list(editable.faces))
bmesh.ops.triangulate(editable, faces=list(editable.faces))
editable.to_mesh(mesh)
editable.free()

def match(point):
    near, _, index, _ = tree.find_nearest(point)
    face = faces[index]
    barycentric = geometry.barycentric_transform(near, *(points[j] for j in face),
                                                  Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1)))
    return index, tuple(max(0.0, value) for value in barycentric)

def spread(span, center, radius):
    t = min(1.0, max(0.0, (span - center + radius) / (2 * radius)))
    return t * t * (3 - 2 * t)


shoulder, elbow, wrist = (position[0] for position in ARM_LANDMARKS.values())
matches = [match(vertex.co) for vertex in mesh.vertices]
groups = {bone.name: body.vertex_groups.new(name=bone.name) for bone in rig.data.bones}
for vertex, (face, barycentric) in zip(mesh.vertices, matches, strict=True):
    weights = {}
    for index, share in zip(faces[face], barycentric):
        for weight in source.vertices[index].groups:
            name = donor.vertex_groups[weight.group].name
            weights[name] = weights.get(name, 0.0) + share * weight.weight
    x, _, z = vertex.co
    span = abs(x)
    if span > .145 and z > 1.31:
        side = "L" if x > 0 else "R"
        arm = spread(span, shoulder, .043)
        forearm = spread(span, elbow, .043)
        hand = spread(span, wrist, .026)
        upper_name, lower_name, hand_name = arm_names(side)
        weights = {f"clavicle.{side}":1-arm, upper_name:arm*(1-forearm),
                   lower_name:arm*forearm*(1-hand), hand_name:arm*forearm*hand}
    influences = sorted(weights.items(), key=lambda item: -item[1])[:4]
    total = sum(weight for _, weight in influences)
    assert total > 0.0
    for name, weight in influences:
        if weight > 0.0:
            groups[name].add([vertex.index], weight / total, "REPLACE")

print("Transferred normalized skin weights", flush=True)
uv = mesh.uv_layers.new(name="Transferred rider paint")
coords = [0.0] * (len(mesh.loops) * 2)
for poly in mesh.polygons:
    poly.use_smooth = False
    center, normal = poly.center.copy(), poly.normal.copy()
    for index in poly.loop_indices:
        point = mesh.vertices[mesh.loops[index].vertex_index].co
        # Resolve texture seams from the face side before projecting corners.
        face, barycentric = match(point.lerp(center, .10) + normal * .008)
        loops = triangles[face].loops
        if normal.y < -.12:
            coords[index*2:index*2+2] = (.5 + .5 * min(.998, max(.002, .5 + point.x / 1.710)),
                                        min(.998, max(.002, (point.z - .025) / 1.774)))
        else:
            old_uv = sum((source_uv[i] * w for i, w in zip(loops, barycentric)), Vector((0, 0)))
            coords[index*2:index*2+2] = (old_uv.x * .5, old_uv.y)

uv.uv.foreach_set("vector", coords)
print("Transferred suit UVs", flush=True)

body.shape_key_add(name="Basis")
for old_key in source_keys:
    if not old_key.name.startswith("Context_"):
        continue
    key = body.shape_key_add(name=old_key.name)
    for vertex in mesh.vertices:
        x, y, z = vertex.co
        if abs(x) > .652 and z > 1.30:
            side = 1 if x > 0 else -1
            if old_key.name.endswith(".L" if side == 1 else ".R"):
                distance = abs(x) - .652
                strength = min(1.0, distance / .14)
                curl = .031 if "Grip" in old_key.name else .044
                key.data[vertex.index].co += Vector((-side * strength**2 * .023,
                                                    0, -strength**2 * curl))

mesh.materials.clear()
mesh.materials.append(source.materials[0])
body.parent = rig
body.modifiers.new("RoadDash authoring rig", "ARMATURE").object = rig
bpy.data.objects.remove(donor, do_unlink=True)
texture_node = next(node for node in mesh.materials[0].node_tree.nodes if node.type == "TEX_IMAGE")
old_image = texture_node.image
guide = bpy.data.images.load(str(ROOT / "output/hunyuan-rider/tpose-first/front-input.png"))
# Work in raw sRGB samples, then use the packed image as sRGB at runtime.
old_image.colorspace_settings.name = "Non-Color"
guide.colorspace_settings.name = "Non-Color"
width, height = old_image.size
old_pixels = np.empty(width * height * 4, np.float32)
old_image.pixels.foreach_get(old_pixels)
guide_w, guide_h = guide.size
guide_pixels = np.empty(guide_w * guide_h * 4, np.float32)
guide.pixels.foreach_get(guide_pixels)
guide_pixels = guide_pixels.reshape(guide_h, guide_w, 4)
front = np.empty((height, width, 4), np.float32)
x_coords = np.linspace(0, guide_w - 1, width).round().astype(int)
for z in range(height):
    row = guide_pixels[round(z * (guide_h - 1) / (height - 1))]
    opaque = np.flatnonzero(row[:, 3] > .85)
    if len(opaque):
        nearest = opaque[abs(x_coords[:, None] - opaque).argmin(axis=1)]
        front[z] = row[nearest]
    else:
        front[z] = (.18, .18, .19, 1)
front[:, :, 3] = 1.0
atlas = bpy.data.images.new("Pixal rider suit atlas", width=width*2, height=height, alpha=True)
atlas.colorspace_settings.name = "Non-Color"
atlas.pixels.foreach_set(np.concatenate((old_pixels.reshape(height, width, 4), front),axis=1).ravel())
atlas.filepath_raw = str(OUT / "rider-base-color.png")
atlas.file_format = "PNG"
atlas.save()
atlas.pack()
atlas.colorspace_settings.name = "sRGB"
texture_node.image = atlas
for bone in rig.pose.bones:
    bone.matrix_basis = Matrix.Identity(4)
bpy.context.view_layer.update()
bpy.ops.object.select_all(action="DESELECT")
rig.select_set(True)
body.select_set(True)
bpy.ops.export_scene.gltf(filepath=str(OUT / "rider.glb"), export_format="GLB",
                          use_selection=True, export_animations=False)
apply_standing(rig)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(OUT / "rider.blend"))
print(f"Pixal3D preview: {len(mesh.polygons)} triangles, {len(mesh.vertices)} vertices", flush=True)
