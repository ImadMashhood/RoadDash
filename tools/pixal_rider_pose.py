"""Shared Pixal3D arm landmarks and seated animation retargeting."""
import math

import bpy
from mathutils import Matrix, Quaternion, Vector

# Lateral placement comes from the T-pose sketch. Depth comes from measured
# sections through the reconstructed sleeve and cuff.
ARM_LANDMARKS = {
    "upper_arm": (.184, .090, 1.437),
    "forearm": (.407, .091, 1.418),
    "hand": (.652, .055, 1.412),
}


def arm_names(side):
    return tuple(f"{part}.{side}" for part in ARM_LANDMARKS)


def stock_seated_matrices(rig, pose):
    for name, rows in pose["bone_basis"].items():
        rig.pose.bones[name].matrix_basis = Matrix(rows)
    bpy.context.view_layer.update()
    return {bone.name: bone.matrix.copy() for bone in rig.pose.bones}


def apply_seated(rig, pose, stock):
    """Rotate the T-pose arms forward from the shoulder with neutral distal joints."""
    rig.matrix_basis = Matrix(pose["rig_matrix"])
    for name, rows in pose["bone_basis"].items():
        rig.pose.bones[name].matrix_basis = Matrix(rows)
    for side, sign in (("L", 1), ("R", -1)):
        for name in (f"clavicle.{side}", *arm_names(side)):
            rig.pose.bones[name].matrix_basis = Matrix.Identity(4)
        bone = rig.pose.bones[f"upper_arm.{side}"]
        axis = bone.bone.matrix_local.to_quaternion()
        forward = Quaternion((0, 0, 1), -sign * math.pi / 2)
        bone.rotation_mode = "QUATERNION"
        bone.rotation_quaternion = axis.inverted() @ forward @ axis
    body = next(obj for obj in rig.children if obj.type == "MESH")
    relax = body.data.shape_keys.key_blocks.get("Seated_Shoulder_Relax")
    if relax is not None:
        relax.value = 0.0
    bpy.context.view_layer.update()
    return {}


def apply_standing(rig):
    """Lower the T-pose arms with a world-space swing and neutral wrist roll."""
    rig.matrix_basis = Matrix.Identity(4)
    for bone in rig.pose.bones:
        bone.matrix_basis = Matrix.Identity(4)
    bpy.context.view_layer.update()
    for side, sign in (("L", 1), ("R", -1)):
        bone = rig.pose.bones[f"upper_arm.{side}"]
        rotation = Quaternion((0, 1, 0), sign * math.radians(78))
        origin = bone.bone.head_local
        frame = rotation.to_matrix().to_4x4() @ bone.bone.matrix_local
        frame.translation = origin
        bone.matrix = frame
        bpy.context.view_layer.update()
