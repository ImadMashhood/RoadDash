"""Read-only extraction of the retained City failure; no game/physics execution."""
import collections
import hashlib
import json
import math
from pathlib import Path
import re
import struct

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
RAW = ROOT/'output/testing/epic01-shutdown-city-default-city-recovery-default'
LOG = RAW/'native.txt'
PERF = RAW/'logs/performance-2644835.jsonl'
CURATED = ROOT/'docs/testing/epic01-completion/recovery-native/epic01-shutdown-city-default-city-recovery-default'
digest = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
lines = LOG.read_text(errors='replace').splitlines()
events = [(i+1, json.loads(l.split(' ', 1)[1])) for i,l in enumerate(lines)
          if l.startswith('RECOVERY_CONTACT_SNAPSHOT ')]
trace = [(i+1,l) for i,l in enumerate(lines) if l.startswith(('STANDUP ', 'ACTUAL_ROUTE '))]
header = next(x for _,x in events if x['event']=='recovery_terminal_contacts')
ray = next(x for _,x in events if x['event']=='fresh_terminal_original_support_ray')
end = next(x for _,x in events if x['event']=='end')
owned = {x['collider']['id']['entity']:x['collider'] for _,x in events if x['event']=='owned_collider'}
external = {}
pairs = []
for no,x in events:
    if x['event']!='pair': continue
    for key in ('collider1','collider2'):
        c=x[key]
        if c['ownership']['class']!='own': external[c['id']['entity']]=c
    pairs.append(dict(line=no,index=x['index'],a=x['collider1']['id']['entity'],
                      b=x['collider2']['id']['entity'],active=x['active'],
                      manifolds=x['manifolds'],manifolds_total=x['manifolds_total']))
compact = dict(header=header,fresh_original_ray=ray,owned_colliders=owned,
               external_contact_colliders=external,pairs=pairs,completeness=end,
               limits='Terminal snapshot only; old rejection trace is a different untimestamped observation. Contact graph is not a complete scene census.')
(OUT/'terminal-snapshot.json').write_text(json.dumps(compact,indent=2)+'\n')
(OUT/'last-rejected-trace.txt').write_text('\n'.join(f'{i}: {l}' for i,l in trace)+'\n')
groups=[]
for no,l in trace:
    if l.startswith('STANDUP candidate '):
        m=re.search(r'x=([^ ]+) z=([^ ]+)',l)
        groups.append(dict(x=float(m[1]),z=float(m[2]),line=no,rejections=[]))
    elif groups and l.startswith(('STANDUP standing_block','ACTUAL_ROUTE contact_block','ACTUAL_ROUTE cast_block')):
        r=dict(line=no,kind=l.split()[1])
        for field in ('dist','time_of_impact'):
            m=re.search(field+r': ([^, }]+)',l)
            if m:r[field]=float(m[1])
        m=re.search('entity=([^ ]+)',l)
        if m:r['entity']=m[1]
        m=re.search(r'normal2: Vec3\(([^)]+)',l)
        if m:r['normal2']=[float(v) for v in m[1].split(',')]
        groups[-1]['rejections'].append(r)
(OUT/'candidate-rejections.json').write_text(json.dumps(groups,indent=2)+'\n')
perf=[json.loads(l) for l in PERF.read_text().splitlines()]
last=perf[-1]
player=next(r for r in last['rider_pace'] if r['id']==0)
norm=lambda v:math.sqrt(sum(x*x for x in v))
rig=[]
for entity,c in owned.items():
    b=c['parent']['body']
    rig.append(dict(entity=entity,kind=c['ownership']['kind'],shape=c['shape']['kind'],
                    linear_mps=norm(b['linear_velocity']),angular_radps=norm(b['angular_velocity']),
                    sleeping=b['sleeping'],position=c['pose']['translation']))
execution=json.loads((CURATED/'execution.json').read_text())
summary=dict(binary_sha256=execution['binary_sha256'],source_manifest_sha256=execution['source_manifest_sha256'],
    git_head=execution['git_head'],raw_log=str(LOG.relative_to(ROOT)),raw_log_sha256=digest(LOG),
    raw_perf=str(PERF.relative_to(ROOT)),raw_perf_sha256=digest(PERF),
    execution_receipt=str((CURATED/'execution.json').relative_to(ROOT)),
    execution_receipt_sha256=digest(CURATED/'execution.json'),
    remount_and_initialization=[dict(line=i+1,text=l) for i,l in enumerate(lines)
        if l.startswith(('Native remount','Native second crash initialized'))],
    terminal_header=header,original_ray_guards=dict(height=ray['hit']['production_height_guard_passes'],
        normal=ray['hit']['production_normal_guard_passes'],drop_m=ray['hit']['torso_to_computed_floor_m']),
    cache_exception_applicable=False,terminal_rig=rig,
    max_ragdoll_linear_mps=max(r['linear_mps'] for r in rig if r['kind']=='ragdoll'),
    max_ragdoll_angular_radps=max(r['angular_radps'] for r in rig if r['kind']=='ragdoll'),
    rejection_counts=dict(collections.Counter(r['kind'] for c in groups for r in c['rejections'])),
    candidate_count=len(groups),final_player=player,
    final_clock={k:last.get(k) for k in ('elapsed_s','race_elapsed_s','player_progress_m','fixture_complete','racing')},
    limits=end,interpretation='Original support/cache guards pass; recorded rejection is own-wreck standing/actual-shape route collision. No universal rigid-route infeasibility or query-artifact conclusion; old buffer predates fresh terminal snapshot.')
(OUT/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
# Exact old buffer poses (f32 restoration) with immutable shapes verified against
# the same-generation terminal entities; these are NOT terminal-time poses.
f32=lambda x:struct.unpack('<f',struct.pack('<f',float(x)))[0]
vec=lambda s:[f32(x.strip()) for x in s.split(',')]
old=[]
for no,l in trace:
    if not l.startswith('STANDUP owned '):continue
    entity=re.search('entity=([^ ]+)',l)[1]
    q=vec(re.search(r'rotation: Quat\(([^)]+)',l)[1])
    p=vec(re.search(r'translation: Vec3\(([^)]+)',l)[1])
    c=owned[entity]
    if c['shape']['kind']=='cuboid':
        assert vec(re.search(r'half_extents: Vec3\(([^)]+)',l)[1])==c['shape']['half_extents']
    elif c['shape']['kind']=='capsule':
        assert f32(re.search(r'radius: ([^ }]+)',l)[1])==c['shape']['radius']
        assert vec(re.search(r'a: Vec3\(([^)]+)',l)[1])==c['shape']['a']
        assert vec(re.search(r'b: Vec3\(([^)]+)',l)[1])==c['shape']['b']
    elif c['shape']['kind']=='compound':
        children=c['shape']['children']
        assert c['shape']['children_total']==c['shape']['children_emitted']==len(children)==1
        child=children[0]
        qs=re.findall(r'rotation: Quat\(([^)]+)',l)
        ps=re.findall(r'translation: Vec3\(([^)]+)',l)
        assert vec(qs[1])==child['local_pose']['rotation_xyzw']
        assert vec(ps[1])==child['local_pose']['translation']
        assert vec(re.search(r'half_extents: Vec3\(([^)]+)',l)[1])==child['shape']['half_extents']
    old.append(dict(entity=entity,pose=dict(translation=p,rotation_xyzw=q),shape=c['shape'],ownership=c['ownership']))
begin=next(l for _,l in trace if l.startswith('STANDUP begin '))
oldtorso=vec(re.search(r'torso=Vec3\(([^)]+)',begin)[1])
oldrotation=vec(re.search(r'rotation=Quat\(([^)]+)',begin)[1])
for phase,bodies,torso in [('last-rejected-untimestamped',old,oldtorso),
                          ('terminal-tick1159',[dict(entity=e,pose=c['pose'],shape=c['shape'],ownership=c['ownership'])
                           for e,c in owned.items()],ray['torso'])]:
    replay=dict(phase=phase,torso=torso,rotation=oldrotation,owned=bodies,
        external=[dict(entity=e,pose=c['pose'],shape=c['shape']) for e,c in external.items()],
        player_progress=player['progress_m'],
        rotation_provenance='Identity captured in old trace; terminal rotation not directly captured, source City straight route identity must be checked in frozen fixture.',
        limits='Frozen query geometry, not a natural articulated dynamic replay. External contact colliders are not a full noncontact scene census; do not mix phases.')
    (OUT/(phase+'-geometry.json')).write_text(json.dumps(replay,indent=2)+'\n')
print('Wrote compact City failure extraction; no physics/game execution.')
