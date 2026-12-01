"""Fit the generated rider to the existing authoring rig and project the reference palette."""
from pathlib import Path
import math
import sys
import bpy
import bmesh
import numpy as np
from mathutils import Matrix, Vector, geometry
from mathutils.bvhtree import BVHTree

root = Path(__file__).resolve().parents[1]
trial = root / 'output/hunyuan-rider'
faceted = '--faceted' in sys.argv
out = root / ('art/hunyuan-rider-faceted' if faceted else 'art/hunyuan-rider')
out.mkdir(exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(root / 'art/approved-rider/approved-rider.blend'))
rig = next(obj for obj in bpy.context.scene.objects if obj.type == 'ARMATURE')
donor = next(obj for obj in rig.children if obj.type == 'MESH')
standing = {bone.name: bone.matrix_basis.copy() for bone in rig.pose.bones}
skin = {bone.name: bone.matrix @ bone.bone.matrix_local.inverted() for bone in rig.pose.bones}
evaluated = donor.evaluated_get(bpy.context.evaluated_depsgraph_get())
posed = evaluated.to_mesh()
points = [v.co.copy() for v in posed.vertices]
posed.calc_loop_triangles()
triangles = [tuple(t.vertices) for t in posed.loop_triangles]
tree = BVHTree.FromPolygons(points, triangles, all_triangles=True)
evaluated.to_mesh_clear()

bpy.ops.import_scene.gltf(filepath=str(trial / 'rider-42.glb'))
body = next(obj for obj in bpy.context.selected_objects if obj.type == 'MESH')
body.name = 'Hunyuan rider'
bpy.context.view_layer.objects.active = body
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
original_points = np.array([v.co[:] for v in body.data.vertices])
low, high = original_points.min(axis=0), original_points.max(axis=0)
center = (low + high) / 2
for vertex in body.data.vertices:
    vertex.co = (vertex.co - Vector(center)) * (1.774 / (high[2] - low[2])) + Vector((0, 0, .912))
# Reduce the standing surface before applying skin weights, so each facet is mesh geometry.
if faceted:
    planes = body.modifiers.new('Merge shallow surface angles', 'DECIMATE')
    planes.decimate_type = 'DISSOLVE'
    planes.angle_limit = math.radians(8)
    bpy.ops.object.modifier_apply(modifier=planes.name)
body.data.calc_loop_triangles()
modifier = body.modifiers.new('Silhouette-preserving triangle reduction', 'DECIMATE')
modifier.ratio = min(1.0, (2600 if faceted else 9000) / len(body.data.loop_triangles))
modifier.use_collapse_triangulate = True
bpy.ops.object.modifier_apply(modifier=modifier.name)
mesh = body.data

# Reference silhouettes have different proportions than the round-trip mesh.
# Use normalized height and full-body width, and sample only opaque reference pixels.
def load_view(name):
    image = bpy.data.images.load(str(trial / f'{name}-input.png'))
    w, h = image.size
    rgba = np.empty(w*h*4, dtype=np.float32)
    image.pixels.foreach_get(rgba)
    return rgba.reshape(h,w,4)

front, back = (load_view(name) for name in ('front', 'back'))
tile_width, tile_height = 512, 1024

def fill_tile(source, rear=False):
    h, w, _ = source.shape
    tile = np.empty((tile_height, tile_width, 4), dtype=np.float32)
    extrapolated = np.zeros((tile_height, tile_width), dtype=bool)
    for row in range(tile_height):
        src = source[round(row*(h-1)/(tile_height-1))]
        mask = src[:,3] > .6
        inset = mask.copy()
        for offset in range(1,5):
            inset &= np.roll(mask,offset) & np.roll(mask,-offset)
        opaque = np.flatnonzero(inset if inset.any() else mask)
        if len(opaque) == 0:
            tile[row] = (.13,.13,.14,1)
            continue
        columns = np.linspace(0, w-1, tile_width)
        right = np.clip(np.searchsorted(opaque,columns),0,len(opaque)-1)
        left = np.maximum(0,right-1)
        nearest = np.where(abs(opaque[left]-columns)<abs(opaque[right]-columns),
                           opaque[left],opaque[right])
        tile[row,:,:3] = src[nearest,:3]
        extrapolated[row] = abs(nearest-columns) > 3
        # Smooth only extrapolated pixels vertically to remove row-to-row silhouette streaks.
        if row > 0:
            outside = abs(nearest-columns) > 3
            tile[row,outside,:3] = .24*tile[row,outside,:3] + .76*tile[row-1,outside,:3]
        tile[row,:,3] = 1
    if not faceted:
        rgb = tile[:,:,:3]
        reference_rgb = rgb.copy()
        row = tile_height - 1 - np.arange(tile_height)[:, None]
        across = abs(np.arange(tile_width)[None, :] - (tile_width-1)/2)

        # Suppress borrowed burgundy on the gloves while preserving glove shading.
        r, g, b = np.moveaxis(rgb, -1, 0)
        glove = (row >= 506) & (row <= 618) & (across > 165)
        strength = np.clip((r-g-.025)/.11, 0, 1) * glove
        gray = .18*r + .63*g + .19*b
        charcoal = np.stack((gray*.98,gray,gray*1.035),axis=-1)
        rgb[:] = rgb*(1-strength[:,:,None])+charcoal*strength[:,:,None]

        # Blend extension streaks and isolated pixels near the original trouser piping.
        # Keep all source helmet pixels and the original stripe positions.
        padded = np.pad(rgb, ((2,2),(2,2),(0,0)),mode='edge')
        smooth = sum(padded[2+dy:tile_height+2+dy,2+dx:tile_width+2+dx]
                     for dy,dx in ((0,0),(-2,0),(2,0),(0,-2),(0,2)))/5
        trousers = (row >= 425) & (row < 851) & (across > 78) & (across < 168)
        amount = np.where(extrapolated & (row > 202), .72, .34*trousers)
        rgb[:] += (smooth-rgb)*amount[:,:,None]
        # Follow the original sleeve and leg trim and merge it into the burgundy.
        r, g, b = np.moveaxis(rgb, -1, 0)
        red = (r-g > .10) & (r-b > .065)
        nearby_red = np.logical_or.reduce([np.roll(red, offset, axis=1)
                                           for offset in range(-15,16)])
        sleeves = (row >= 232) & (row < 476) & (across > 123)
        legs = (row >= 425) & (row < 856) & (across > 78) & (across < 200)
        piping = legs & nearby_red & (r > .32) & (g > .28) & (r-g < .20)
        material_light = np.clip(rgb.mean(axis=2)-.25,-.10,.18)
        burgundy = np.array((.43,.13,.19)) + material_light[:,:,None]*.30
        piping_edge = np.logical_or.reduce([np.roll(piping,offset,axis=1)
                                            for offset in range(-2,3)])
        rgb[piping_edge] = burgundy[piping_edge]

        # Paint the sleeve as two clean panels with a charcoal elbow break.
        sleeve_rows = (235,260,290,320,344,360,378,415,452,475)
        center = np.interp(row,sleeve_rows,
                           (135,146,151,162,174,181,184,193,200,207) if not rear
                           else (125,136,142,151,164,175,184,193,202,207))
        width = np.interp(row,sleeve_rows,(5,18,18,18,17,15,15,17,12,7))
        sleeve_region = sleeves & (across >= center-width-11)
        sleeve_panel = sleeve_region & (abs(across-center) < width)
        sleeve_panel &= ((row < 348) | (row >= 365)) & (row < 466)
        stray = sleeve_region & ~sleeve_panel & (red | (nearby_red & (r > .42) & (g > .35)))
        stray_trim = sleeves & ~sleeve_panel & nearby_red & (r > .42) & (g > .35) & (r-g < .22)
        sleeve_leather = np.array((.19,.19,.20)) + material_light[:,:,None]*.24
        rgb[stray | stray_trim] = sleeve_leather[stray | stray_trim]
        rgb[sleeve_panel] = burgundy[sleeve_panel]

        # Both projections share the same chest band height and palette at the side seam.
        chest = across < 126
        chest_band = (row >= 242) & (row < 316) & chest
        rgb[chest_band] = burgundy[chest_band]
        old_trim = (row >= 316) & (row < 331) & chest & (rgb.min(axis=2) > .30)
        rgb[old_trim] = (.25,.24,.24)

        # The folded knee assembly is black all the way around the leg.
        # Preserve the reference folds as tonal variation within the black leather.
        knee = (row >= 645) & (row <= 737)
        fold_light = np.clip(reference_rgb.mean(axis=2),.07,.48)
        black_knee = np.array((.079,.081,.087)) + fold_light[:,:,None]*.23
        rgb[:] = np.where(knee[:,:,None],black_knee,rgb)

        # Read the lower shell and collar boundary from the original rider projection.
        # A narrow dark edge follows the helmet underside into the rear rim.
        original_red = ((reference_rgb[:,:,0]-reference_rgb[:,:,1] > .105)
                        & (reference_rgb[:,:,0]-reference_rgb[:,:,2] > .07))
        rim_start = 122 if rear else 135
        lower_shell = (row >= rim_start) & (row < 165) & (across < 118)
        shell = ((row < rim_start) & (across < 155)) | (lower_shell & original_red)
        light = np.clip(smooth.mean(axis=2)-.32,-.16,.25)
        shell_light = light
        if not rear:
            # Remove the old image-projected brow shadow above the new gasket.
            clean_brow = np.clip(np.minimum(row-43,145-row)/10,0,1)
            shell_light = light*(1-clean_brow)
        shell_color = np.array((.57,.095,.14)) + shell_light[:,:,None]*.44
        rgb[shell] = shell_color[shell]
        rgb[lower_shell & ~original_red] = reference_rgb[lower_shell & ~original_red]*.73
        padding = np.pad(original_red,((0,5),(0,0)),constant_values=False)
        edge = lower_shell & original_red & ~padding[5:5+tile_height]
        rgb[edge] = np.array((.085,.08,.091)) + light[edge,None]*.20
        if not rear:
            # Trace the ridge from the straight-on clay render. Convert its square
            # camera coordinates back into the standing projection used by the atlas.
            trace_x = (0,15,30,53,72,88,99,104)
            def trace(samples):
                clay_y = np.interp(across,trace_x,samples)
                z = 1.65 + (330-clay_y)*.34/660
                return (1-(z-.025)/1.774)*(tile_height-1)
            brow_outer = trace((281,281,281,280,274,268,259,259))
            brow_inner = trace((307,307,309,306,300,295,288,288))
            # A cosine blend gives the center notch a tangent at its tip.
            notch = .5-.5*np.cos(np.pi*np.clip(across/29,0,1))
            chin_inner = np.where(across < 29,trace((466,)*8) +
                                  notch*(trace((487,)*8)-trace((466,)*8)),
                                  trace((466,478,488,474,451,422,375,350)))
            chin_outer = trace((515,510,506,496,476,451,400,350))

            def coverage(top,bottom,half_width):
                distance = np.minimum(np.minimum(row-top,bottom-row),half_width-across)
                return np.clip(distance+.5,0,1)[:,:,None]

            gasket = coverage(brow_outer,chin_outer,99)
            rgb[:] += (np.array((.095,.103,.124))-rgb)*gasket
            glass = coverage(brow_inner,chin_inner,94)
            falloff = np.clip((row-brow_inner)/np.maximum(1,chin_inner-brow_inner),0,1)
            highlights = np.clip((np.arange(tile_width)[None,:]-192-(row-75)*.38)/15,0,1)
            reflection = np.array((.36,.49,.60)) - falloff[:,:,None]*.14 + highlights[:,:,None]*.11
            rgb[:] += (reflection-rgb)*glass
    if faceted:
        r, g, b = np.moveaxis(tile[:,:,:3], -1, 0)
        row = (tile_height - 1 - np.arange(tile_height))[:, None]
        across = abs(np.arange(tile_width)[None, :] - (tile_width - 1) / 2)
        charcoal = (.172, .174, .185)
        burgundy = (.37, .075, .133)
        shell = (.66, .10, .14)
        ink = np.full_like(tile[:,:,:3], charcoal)
        pale = (r > .62) & (g > .56) & (abs(r - b) < .22)
        # Paint a shared, smooth outer-leg boundary on both tiles.
        # It follows the thigh taper and calf flare without inheriting reference folds.
        leg_edge = np.interp(row, (425, 500, 565, 625, 674, 715, 766, 815, 852),
                            (96, 115, 111, 108, 108, 112, 123, 124, 124))
        leg_outer = np.interp(row, (425, 480, 535, 600, 680, 735, 786, 852),
                             (129, 151, 173, 172, 169, 170, 171, 155))
        leg_panel = (row >= 425) & (row < 852) & (across >= leg_edge) & (across < leg_outer)
        ink[leg_panel] = burgundy

        # A shared sleeve mask keeps the stripe continuous at the elbow and side seam.
        sleeve_center = np.interp(row, (243, 290, 345, 370, 466),
                                  (142, 157, 178, 188, 192))
        sleeve_width = np.interp(row, (243, 310, 346, 382, 466),
                                 (12, 15, 14, 19, 9))
        sleeve = (row >= 243) & (row < 468) & (abs(across - sleeve_center) < sleeve_width)
        ink[sleeve] = burgundy

        torso = (across < 119) & (row >= 233) & (row <= 332)
        ink[torso & (row >= 241) & (row < 322)] = burgundy
        buckle = pale & (across < 29) & (row >= 392) & (row < 425)
        if not rear:
            ink[buckle] = (.62, .61, .58)

        # Use one clean red shell. The neck remains charcoal below the rim.
        helmet_limit = (147 - 7*(across/100)**2 if rear
                        else 180 - 25*(across/100)**2)
        helmet = np.broadcast_to(row < helmet_limit, ink.shape[:2])
        ink[helmet] = shell
        if not rear:
            top = 60 + 5*(across/93)**2
            bottom = 116 - 27*(across/93)**3 - 5*np.exp(-(across/20)**2)
            gasket = (across < 93) & (row >= top) & (row <= bottom)
            glass = (across < 89) & (row >= top+4) & (row <= bottom-4)
            ink[gasket] = (.09, .11, .135)
            ink[glass] = (.41, .54, .64)
            ink[glass & (row >= bottom-11)] = (.34, .46, .56)
        tile[:,:,:3] = ink
    return tile

atlas = bpy.data.images.new('Rider reference atlas', width=2*tile_width, height=tile_height, alpha=False)
atlas.colorspace_settings.name = 'Non-Color'
atlas.pixels.foreach_set(np.concatenate([fill_tile(front), fill_tile(back, rear=True)],axis=1).ravel())
atlas.filepath_raw = str(out/'rider-base-color.png')
atlas.file_format = 'PNG'
atlas.save()
atlas.pack()
atlas.colorspace_settings.name = 'sRGB'
uv = mesh.uv_layers.new(name='Rider front and back')
for poly in mesh.polygons:
    px, py, pz = poly.center
    rear = py > .005 and poly.normal.y > -.10
    if not faceted and pz > 1.52:
        # Cylindrical unwrap at the temples: keep the glass on the forward shell
        # even where the front and rear projections overlap in x.
        rear = py > -.025
    # Pull the torso side faces into the common stripe area of the atlas.
    # Leave the separate sleeve islands on their own paint coordinates.
    torso_side = 1.20 < pz < 1.405 and abs(px) < .195
    knee_guard = faceted and .440 < pz < .645 and py < -.035 and (poly.normal.y < -.12 or py < -.059)
    glove = faceted and abs(poly.center.x) > .218 and .71 < poly.center.z < .935
    for loop in poly.loop_indices:
        x,y,z = mesh.vertices[mesh.loops[loop].vertex_index].co
        u = max(.002,min(.998,.5 + (-x if rear else x)/.655))
        v = max(.001,min(.999,(z-.025)/1.774))
        if torso_side:
            limit = .218 if faceted else .238
            u = max(.5-limit,min(.5+limit,u))
        if not faceted:
            # Bend the atlas band around each knee using the standing mesh depth.
            # Both projection tiles use the same surface coordinates at their join.
            depth = float(np.clip((y+.005)/.088,-1,1))
            outer = float(np.clip(abs(abs(x)-.127)/.075,0,1))
            upper_curve = -.027*depth - .014*outer**2
            lower_curve = .036*depth + .019*outer**2
            upper_weight = max(0,1-abs(z-.680)/.088)
            lower_weight = max(0,1-abs(z-.520)/.094)
            v -= (upper_curve*upper_weight + lower_curve*lower_weight)/1.774
        if not faceted and not rear:
            # Pull forward knee-pad UVs inward to leather and keep the piping on the flank.
            depth = np.clip((-.043-y)/.030,0,1)
            height = np.clip(min(z-.48,.655-z)/.022,0,1)
            shift = .062*depth*height
            if abs(x) > .10:
                u -= math.copysign(shift,x)
        # Keep the glove and protruding knee guard on the charcoal swatch.
        if glove or knee_guard:
            uv.data[loop].uv = (.25,.02)
        else:
            uv.data[loop].uv = ((u + int(rear))*.5,v)

distances = []
posed_positions = [v.co.copy() for v in mesh.vertices]
shape_keys = donor.data.shape_keys.key_blocks
morph_deltas = {key.name: [] for key in shape_keys if key.name.startswith('Context_')}
groups = {bone.name: body.vertex_groups.new(name=bone.name) for bone in rig.data.bones}
for vertex in mesh.vertices:
    i = vertex.index
    x,y,z = p = vertex.co.copy()
    near, _, index, distance = tree.find_nearest(p)
    ids = triangles[index]
    a,b,c = (points[j] for j in ids)
    bary = geometry.barycentric_transform(near,a,b,c,Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1)))
    weights = {}
    for j, coefficient in zip(ids,bary):
        for group in donor.data.vertices[j].groups:
            name = donor.vertex_groups[group.group].name
            # Prevent cross-skinning where the relaxed gloves nearly touch the thighs.
            if .72 < z < .94:
                arm = name.startswith(('hand.','forearm.'))
                if (abs(x) > .218) != arm:
                    continue
            weights[name] = weights.get(name,0) + max(0,coefficient)*group.weight
    # Reduce to the four influences supported by the standard glTF skin path.
    weights = dict(sorted(weights.items(),key=lambda pair: -pair[1])[:4])
    if not weights or sum(weights.values()) < 1e-8:
        side = 'L' if x > 0 else 'R'
        weights = {('hand.' if abs(x) > .218 else 'thigh.')+side: 1}
    total = sum(weights.values())
    matrix = Matrix(((0,0,0,0),)*4)
    for name, weight in weights.items():
        if weight > 0:
            groups[name].add([i],weight/total,'REPLACE')
            matrix += skin[name]*(weight/total)
    vertex.co = matrix.inverted() @ p
    distances.append(distance)
    for name, values in morph_deltas.items():
        delta = sum(((shape_keys[name].data[j].co-shape_keys[0].data[j].co)*max(0,w)
                     for j,w in zip(ids,bary)),Vector())
        values.append(delta if abs(x) > .215 and .70 < z < .94 else Vector())
for poly in mesh.polygons:
    poly.use_smooth = False
body.shape_key_add(name='Basis')
for name, deltas in morph_deltas.items():
    key = body.shape_key_add(name=name)
    for i, delta in enumerate(deltas):
        key.data[i].co = mesh.vertices[i].co + delta
    assert any(d.length > .001 for d in deltas), name
# Remove narrow generation bridges that become long stretched faces in the bind pose.
bm = bmesh.new()
bm.from_mesh(mesh)
bm.verts.ensure_lookup_table()
bridges = [edge for edge in bm.edges
           if all(.69 < posed_positions[v.index].z < .96 for v in edge.verts)
           and (edge.verts[0].co-edge.verts[1].co).length > .19
           and (posed_positions[edge.verts[0].index]-posed_positions[edge.verts[1].index]).length < .13]
print('Removing hand-to-thigh bridge edges:',len(bridges),flush=True)
bmesh.ops.delete(bm, geom=bridges, context='EDGES_FACES')
# Keep the main connected surface after removing the generation bridges.
remaining = set(bm.verts)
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
main_surface = max(components,key=len)
loose = [v for part in components if part is not main_surface for v in part]
bmesh.ops.delete(bm,geom=loose,context='VERTS')
bmesh.ops.holes_fill(bm,edges=[edge for edge in bm.edges if edge.is_boundary],sides=16)
bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
bmesh.ops.triangulate(bm,faces=list(bm.faces))
bm.to_mesh(mesh)
bm.free()
material = bpy.data.materials.new('Rider projected colors')
material.use_nodes = True
nodes = material.node_tree.nodes
bsdf = nodes.get('Principled BSDF')
bsdf.inputs['Roughness'].default_value = .74
color_node = nodes.new('ShaderNodeTexImage')
color_node.image = atlas
color_node.extension = 'EXTEND'
material.node_tree.links.new(color_node.outputs['Color'],bsdf.inputs['Base Color'])
mesh.materials.clear()
mesh.materials.append(material)
body.parent = rig
body.modifiers.new('RoadDash authoring rig','ARMATURE').object = rig
bpy.data.objects.remove(donor,do_unlink=True)
for bone in rig.pose.bones:
    bone.matrix_basis = Matrix.Identity(4)
bpy.context.view_layer.update()
bpy.ops.object.select_all(action='DESELECT')
rig.select_set(True)
body.select_set(True)
bpy.ops.export_scene.gltf(filepath=str(out/'rider.glb'),export_format='GLB',use_selection=True, export_animations=False)
for bone in rig.pose.bones:
    bone.matrix_basis = standing[bone.name]
bpy.context.view_layer.update()
bpy.context.preferences.filepaths.save_version = 0
bpy.data.orphans_purge(do_recursive=True)
bpy.ops.wm.save_as_mainfile(filepath=str(out/'rider.blend'))
print('FIT',len(mesh.polygons),len(mesh.vertices),'median distance',np.median(distances),'p95',np.percentile(distances,95))
