"""Read-only binding from frozen release binary to Cargo's actual dependency fingerprints."""
from pathlib import Path
import json
import run_physical_qualification as h

def bind(out,label):
 target=out/'targets'/label;seal=json.loads((out/'frozen'/label/'attestation.json').read_text());assert h.digest(target/'release/road-dash')==seal['binary_sha256'];assert h.digest(Path(seal['binary']))==seal['binary_sha256']
 markers=sorted((target/'release/.fingerprint').glob('road-dash-*/bin-road-dash.json'),key=lambda p:p.stat().st_mtime_ns);assert markers;binmeta=json.loads(markers[-1].read_text())
 def lib(name,package,expected):
  choices=[]
  for marker in(target/'release/.fingerprint').glob(package+'-*/lib-'+name):
   try:fingerprint=int.from_bytes(bytes.fromhex(marker.read_text().strip()),'little')
   except ValueError:continue
   candidate=target/'release/deps'/('lib'+name+'-'+marker.parent.name[len(package)+1:]+'.rlib')
   if fingerprint==expected and candidate.exists():choices.append((marker,candidate))
  assert choices,(name,expected);assert len({h.digest(p)for _,p in choices})==1;return choices[0]
 expected=next(d[3]for d in binmeta['deps']if d[1]=='road_dash');m,p=lib('road_dash','road-dash',expected);metadata=json.loads(m.with_suffix('.json').read_text());libraries={'road_dash':p};record={'frozen_binary_sha256':seal['binary_sha256'],'binary_marker':str(markers[-1]),'self_library_marker':str(m),'self_fingerprint':expected,'dependencies':{}}
 for name in ['bevy','bevy_rapier3d','serde_json']:
  expected=next(d[3]for d in metadata['deps']if d[1]==name);m,p=lib(name,name,expected);libraries[name]=p;record['dependencies'][name]={'expected_fingerprint':expected,'marker':str(m),'path':str(p),'sha256':h.digest(p)}
 adapter=json.loads(Path(record['dependencies']['bevy_rapier3d']['marker']).with_suffix('.json').read_text());expected=next(d[3]for d in adapter['deps']if d[1]=='rapier3d');m,p=lib('rapier3d','rapier3d',expected);record['rapier_features']=json.loads(m.with_suffix('.json').read_text())['features'];record['rapier_library']={'path':str(p),'sha256':h.digest(p),'marker':str(m)}
 record['rlibs']={k:{'path':str(p),'sha256':h.digest(p)}for k,p in libraries.items()};return libraries,record,seal
