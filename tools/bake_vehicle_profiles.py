#!/usr/bin/env python3
"""Bake collision hull point clouds from RoadDash's original semantic car GLBs.

No external geometry or physics tuning. Positions are normalized exactly like
PropArt::fitted. Convex closure of the cabin's authored glazing is intentional.
Triangle-connected components keep the four tires and bumpers separate.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
BUILDERS = {'hatchback', 'sedan', 'sports_car', 'taxi', 'van', 'pickup'}
SEMANTICS = {'chassis', 'shaped_body_panels', 'sloped_cabin_glazing', 'tire',
             'bumper', 'lower_cab_shell', 'bed_sides', 'bed_deck', 'tailgate',
             'taxi_roof_sign'}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_glb(path):
    data = path.read_bytes()
    magic, version, length = struct.unpack_from('<III', data)
    assert magic == 0x46546c67 and version == 2 and length == len(data)
    offset, doc, binary = 12, None, None
    while offset < len(data):
        size, kind = struct.unpack_from('<II', data, offset)
        chunk = data[offset + 8:offset + 8 + size]
        if kind == 0x4e4f534a:
            doc = json.loads(chunk)
        elif kind == 0x004e4942:
            binary = chunk
        offset += 8 + size
    return doc, binary


def accessor(doc, binary, index):
    a = doc['accessors'][index]
    view = doc['bufferViews'][a['bufferView']]
    assert view.get('buffer', 0) == 0 and 'sparse' not in a
    kind = {5126: 'f', 5125: 'I', 5123: 'H', 5121: 'B'}[a['componentType']]
    count = {'VEC3': 3, 'SCALAR': 1}[a['type']]
    fmt = '<' + kind * count
    stride = view.get('byteStride', struct.calcsize(fmt))
    start = view.get('byteOffset', 0) + a.get('byteOffset', 0)
    return [struct.unpack_from(fmt, binary, start + i * stride) for i in range(a['count'])]


def bake():
    records = []
    props = json.loads((ROOT / 'content/props.json').read_text())['records']
    for prop in props:
        if prop['builder'] not in BUILDERS:
            continue
        path = ROOT / 'art/props/mesh_assets' / prop['files'][0]
        doc, binary = read_glb(path)
        hulls = []
        for node in doc['nodes']:
            if 'mesh' not in node:
                continue
            # Current original export bakes all transforms. Fail rather than
            # silently baking a future transformed asset in the wrong frame.
            assert not any(k in node for k in ('matrix', 'translation', 'rotation', 'scale'))
            semantic = node['name'].split('.')[0]
            if semantic not in SEMANTICS:
                continue
            for primitive in doc['meshes'][node['mesh']]['primitives']:
                assert primitive.get('mode', 4) == 4
                positions = accessor(doc, binary, primitive['attributes']['POSITION'])
                positions = [tuple(round(x, 6) for x in p) for p in positions]
                canonical = sorted(set(positions))
                lookup = {p: i for i, p in enumerate(canonical)}
                indices = [lookup[positions[v[0]]] for v in accessor(doc, binary, primitive['indices'])]
                parents = list(range(len(canonical)))
                def find(i):
                    while parents[i] != i:
                        parents[i] = parents[parents[i]]
                        i = parents[i]
                    return i
                for i in range(0, len(indices), 3):
                    a, b, c = indices[i:i + 3]
                    parents[find(b)] = find(a)
                    parents[find(c)] = find(a)
                groups = {}
                for i, p in enumerate(canonical):
                    groups.setdefault(find(i), []).append(p)
                for points in groups.values():
                    if len(points) < 4:
                        raise ValueError(f'non-solid component {prop["id"]} {semantic}')
                    size, center = prop['size'], prop['center']
                    normalized = [[round((p[axis] - center[axis]) / size[axis]
                                         + (0.5 if axis == 1 else 0), 7)
                                   for axis in range(3)] for p in points]
                    assert all(abs(p[0]) <= .500001 and -.000001 <= p[1] <= 1.000001
                               and abs(p[2]) <= .500001 for p in normalized)
                    hulls.append({'semantic': semantic, 'points': sorted(normalized)})
        assert any(h['semantic'] == 'sloped_cabin_glazing' for h in hulls)
        records.append({'prop_id': prop['id'], 'model_path': prop['files'][0],
                        'model_sha256': digest(path), 'hulls': hulls})
    return {'schema_version': 1, 'authoring_source_sha256': digest(ROOT / 'tools/build_prop_meshes.py'),
            'records': records}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    encoded = json.dumps(bake(), separators=(',', ':'), allow_nan=False) + '\n'
    output = ROOT / 'output/testing/epic01-completion/vehicle-profiles.json'
    if args.check:
        assert output.read_text() == encoded, 'vehicle collision profiles are stale'
    else:
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(encoded)
    metadata = json.loads(encoded)
    for record in metadata['records']:
        record['hull_point_counts'] = [{'semantic': h['semantic'], 'points': len(h['points'])} for h in record.pop('hulls')]
    manifest = ROOT / 'content/vehicle_profile_sources.json'
    manifest_text = json.dumps(metadata, indent=2) + '\n'
    if args.check:
        assert manifest.read_text() == manifest_text, 'vehicle source manifest is stale'
    else:
        manifest.write_text(manifest_text)
    print(f'{len(json.loads(encoded)["records"])} original vehicle profiles verified ({len(encoded)} bytes)')


if __name__ == '__main__':
    main()
