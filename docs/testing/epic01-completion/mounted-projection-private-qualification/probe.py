import json,struct,math,ctypes
from pathlib import Path
f=lambda x:struct.unpack('f',struct.pack('f',x))[0]
add=lambda a,b:f(a+b)
mul=lambda a,b:f(a*b)
def quat(q):
 x,y,z,w=q;x2,y2,z2=[add(v,v)for v in [x,y,z]];xx,xy,xz,yy,yz,zz,wx,wy,wz=[mul(a,b)for a,b in [(x,x2),(x,y2),(x,z2),(y,y2),(y,z2),(z,z2),(w,x2),(w,y2),(w,z2)]]
 return [[add(1,-add(yy,zz)),add(xy,wz),add(xz,-wy)],[add(xy,-wz),add(1,-add(xx,zz)),add(yz,wx)],[add(xz,wy),add(yz,-wx),add(1,-add(xx,yy))]]
def mv(m,v):return [add(add(mul(m[0][i],v[0]),mul(m[1][i],v[1])),mul(m[2][i],v[2]))for i in range(3)]
def tr(m,t,p):return [add(x,y)for x,y in zip(mv(m,p),t)]
def comp(m,t,n,u):return [mv(m,c)for c in n],tr(m,t,u)
def side(a,b,p):return (b[0]-a[0])*(p[2]-a[2])-(b[2]-a[2])*(p[0]-a[0])
def deficit(foot,g):
 poly=foot[:];sgn=1 if side(g[0],g[1],g[2])>0 else -1
 for a,b in zip(g,g[1:]+g[:1]):
  result=[]
  for p,q in zip(poly,poly[1:]+poly[:1]):
   dp,dq=sgn*side(a,b,p),sgn*side(a,b,q)
   if dp>=0:result.append(p)
   if (dp>=0)!=(dq>=0):
    t=dp/(dp-dq);result.append([p[i]+t*(q[i]-p[i])for i in range(3)])
  poly=result
  if not poly:return None
 a,b,c=g;den=side(a,b,c)
 def y(p):
  u=side(p,b,c)/den;v=side(a,p,c)/den;w=1-u-v;return u*a[1]+v*b[1]+w*c[1]
 return max(y(p)-p[1]for p in poly)
b=Path('output/testing/epic01-native-source-5d18dc59/output/testing/epic01-observers-desert-mounted/mount-9-route0-10600/captures');rows=json.load(open(b/'native-hoof-observations.json'));r=rows[2];v=r['actual_native_hoof_geometry'];local=json.load(open(b/'native-hoof-mesh-identities.json'))['actual_mesh_local_triangles'];sources=json.load(open('output/testing/mount-leaf-diagnosis/full-patrol-support-index.json'))['source_triangles'];g=next(x['post_rebase_world_f32']for x in sources if x['source_id']=='terrain/3/61/triangle/589');leg=v['actual_leg_graphs'][2];root=v['root'];m,t=quat(root['rotation_xyzw']),root['position'];m,t=comp(m,t,quat(leg['upper'][1]),leg['upper'][0]);m,t=comp(m,t,quat(leg['lower'][1]),leg['lower'][0]);tri=[tr(m,t,p)for p in local[149]];result={'measured_deficit':v['max_signed_render_deficit_m'],'python_f32_approximation':deficit(tri,g),'foot_local':local[149],'foot_world':tri,'ground':g};print(json.dumps(result,indent=2));Path('/tmp/epic01-mount9-diagnosis/numeric-probe.json').write_text(json.dumps(result,indent=2)+'\n')
def decompose_y(q):
 m=quat(q);normal=[]
 for c in m:
  length=f(math.sqrt(add(add(mul(c[0],c[0]),mul(c[1],c[1])),mul(c[2],c[2]))));inv=f(1/length);normal.append([mul(x,inv)for x in c])
 m00,m01,m02=normal[0];m10,m11,m12=normal[1];m20,m21,m22=normal[2];four=add(add(1,-m22),add(m11,-m00));inv=f(.5/f(math.sqrt(four)));return [mul(add(m01,m10),inv),mul(four,inv),mul(add(m12,m21),inv),mul(add(m20,-m02),inv)]
def bits(x):return struct.unpack('I',struct.pack('f',x))[0]
def frombits(x):return struct.unpack('f',struct.pack('I',x))[0]
def probe_q(q):
 m,t=quat(q),root['position'];m,t=comp(m,t,quat(leg['upper'][1]),leg['upper'][0]);m,t=comp(m,t,quat(leg['lower'][1]),leg['lower'][0]);return deficit([tr(m,t,p)for p in local[149]],g)
q=root['rotation_xyzw'];variants=[]
for iy in range(-3,4):
 for iw in range(-32,33):
  pre=[0.,frombits(bits(q[1])+iy),0.,frombits(bits(q[3])+iw)];post=decompose_y(pre)
  if post==q:variants.append({'input_quat':pre,'roundtrip_equals_captured':True,'pre_deficit_same_captured_rootY':probe_q(pre),'post_deficit':probe_q(post)})
result['captured_quaternion_bevy_roundtrip']=decompose_y(q);result['candidate_preimage_count']=len(variants);result['candidate_preimages']=variants;Path('/tmp/epic01-mount9-diagnosis/numeric-probe.json').write_text(json.dumps(result,indent=2)+'\n');print('roundtrip',decompose_y(q),'preimages',len(variants),'pre clear candidates',[(v['input_quat'],v['pre_deficit_same_captured_rootY'])for v in variants if v['pre_deficit_same_captured_rootY']<=0][:5])
libm=ctypes.CDLL('libm.so.6');libm.sinf.argtypes=[ctypes.c_float];libm.sinf.restype=ctypes.c_float;libm.cosf.argtypes=[ctypes.c_float];libm.cosf.restype=ctypes.c_float
half=f(math.atan2(q[1],q[3]));valid=[]
for i in range(-12,13):
 h=frombits(bits(half)+i);pre=[0.,libm.sinf(h),0.,libm.cosf(h)];post=decompose_y(pre)
 if post==q:valid.append({'half_angle':h,'pre_quat':pre,'post_quat':post,'pre_deficit_same_captured_rootY':probe_q(pre)})
result['nearby_sin_cos_preimages']=valid;Path('/tmp/epic01-mount9-diagnosis/numeric-probe.json').write_text(json.dumps(result,indent=2)+'\n');print('sincospreimages',valid)
