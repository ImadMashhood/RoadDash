"""Extract and reduce the largest surface in the raw Pixal3D rider."""
from pathlib import Path

import fast_simplification
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
import trimesh

output = Path(__file__).resolve().parents[1] / "output/pixal3d-rider"
raw = trimesh.load(output / "rider-42.glb", force="mesh", process=False)
faces = raw.faces
edges = coo_matrix((np.ones(faces.size, dtype=np.int8),
                    (faces.ravel(), faces[:, [1, 2, 0]].ravel())),
                   shape=(len(raw.vertices),) * 2)
_, labels = connected_components(edges.tocsr(), directed=False)
face_labels = labels[faces[:, 0]]
dominant = np.bincount(face_labels).argmax()
raw.update_faces(face_labels == dominant)
raw.remove_unreferenced_vertices()
vertices, faces = fast_simplification.simplify(raw.vertices, raw.faces, target_count=12000)
mesh = trimesh.Trimesh(vertices=vertices, faces=faces, process=False)
mesh.export(output / "rider-reduced.glb")
print(f"Reduced mesh: {len(vertices)} vertices, {len(faces)} faces")
