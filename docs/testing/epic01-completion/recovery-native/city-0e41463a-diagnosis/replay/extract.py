from pathlib import Path
import json,re,struct
b=Path(__file__).parent;n=Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-source-0e41463a/output/testing/epic01-direction-final-city-default-city-recovery-default/native.txt')
f32=lambda x:struct.unpack('f',struct.pack('f',x))[0]
def vec(s):return [float(x) for x in s.split(',')]
t=json.loads((b/'terminal.json').read_bytes());owned={c['id']['entity']:c for c in t['owned']};out=[]
for line in n.open():
 if not line.startswith('STANDUP owned '):continue
 e=re.search(r'entity=(\S+)',line).group(1);c=json.loads(json.dumps(owned[e]));c['pose']={'finite':True,'rotation_xyzw':vec(re.search(r'rotation: Quat\(([^)]+)\)',line).group(1)),'translation':vec(re.search(r'translation: Vec3\(([^)]+)\)',line).group(1))};s=c['shape']
 if s['kind']=='cuboid':assert [f32(x) for x in vec(re.search(r'half_extents: Vec3\(([^)]+)\)',line).group(1))]==s['half_extents']
 elif s['kind']=='capsule':
  assert [f32(x) for x in vec(re.search(r'a: Vec3\(([^)]+)\)',line).group(1))]==s['a'];assert [f32(x) for x in vec(re.search(r'b: Vec3\(([^)]+)\)',line).group(1))]==s['b'];assert f32(float(re.search(r'radius: ([\d.eE+-]+)',line).group(1)))==s['radius']
 elif s['kind']=='compound':
  assert len(s['children'])==1 and s['children_truncated']==0
  ch=s['children'][0];assert [f32(x) for x in vec(re.findall(r'translation: Vec3\(([^)]+)\)',line)[1])]==ch['local_pose']['translation'];assert [f32(x) for x in vec(re.search(r'half_extents: Vec3\(([^)]+)\)',line).group(1))]==ch['shape']['half_extents']
 else:raise ValueError('unsupported shape '+s['kind'])
 out.append(c)
assert len(out)==17
line=next(l for l in n.open() if l.startswith('STANDUP begin '));torso=vec(re.search(r'torso=Vec3\(([^)]+)\)',line).group(1))
d={**t,'label':'last-rejected-buffer-UNTIMESTAMPED','fixed_tick':None,'torso':torso,'owned':out,'snapshot_rows':None,'timestamp_limit':'Separate last-query pose; cannot retime it to terminal1163. External slab shapes are static and shared from fresh snapshot, explicitly assumed unchanged.'};(b/'buffer.json').write_text(json.dumps(d,indent=2)+'\n')
for l in n.open():
 if l.startswith('RECOVERY_FIRST_FAILURE_STATE '):
  d=json.loads(l.split(' ',1)[1])
  if d['event']=='first_live_failed_standing':(b/'first-failure-controller.json').write_text(json.dumps(d,indent=2)+'\n');break
print('two distinct17-pose datasets; buffer shape dimensions verified exactf32 against terminal shape metadata')
