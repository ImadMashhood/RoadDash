import json,math,struct
from pathlib import Path
p=Path('/tmp/epic01-modern-band-observations');rows=json.loads((p/'first-excess-snapshots.json').read_text());r=next(x for x in rows if x['case']=='jointed_spin_corner')
def f(x):return struct.unpack('f',struct.pack('f',x))[0]
def add(a,b):return f(a+b)
def mul(a,b):return f(a*b)
def dot3(a,b):return add(add(mul(a[0],b[0]),mul(a[1],b[1])),mul(a[2],b[2]))
def nlerp(a,b,t):
 products=[mul(x,y)for x,y in zip(a,b)];d=add(add(products[0],products[2]),add(products[1],products[3]));a=[-v for v in a]if d<0 else a
 q=[add(mul(x,f(1-t)),mul(y,t))for x,y in zip(a,b)];v=[mul(x,x)for x in q];length=f(math.sqrt(add(add(v[0],v[2]),add(v[1],v[3]))));return [f(x/length)for x in q]
def rotate(q,v):
 b=q[:3];w=q[3];s=add(mul(w,w),-dot3(b,b));d=mul(dot3(v,b),2.);ww=mul(w,2.)
 cross=[add(mul(b[1],v[2]),-mul(b[2],v[1])),add(mul(b[2],v[0]),-mul(b[0],v[2])),add(mul(b[0],v[1]),-mul(b[1],v[0]))]
 return[add(add(mul(v[i],s),mul(b[i],d)),mul(cross[i],ww))for i in range(3)]
def bounds(q,c):
 corners=[]
 for mask in range(8):
  v=[f(h if mask&(1<<i)else-h)for i,h in enumerate([.45,.18,.18])];v=rotate(q,v);corners.append([add(v[i],c[i])for i in range(3)])
 return{'min':[min(x[i]for x in corners)for i in range(3)],'max':[max(x[i]for x in corners)for i in range(3)]}
t=r['sample_fraction'];q=nlerp(r['before_rotation'],r['final_rotation'],t);c=[add(mul(a,f(1-t)),mul(b,t))for a,b in zip(r['before_translation'],r['final_translation'])]
b1=bounds(r['sample_rotation'],r['sample_translation']);b2=bounds(q,c);bottom=f(f(r['target_translation'][1])-f(.025));delta=[b-a for a,b in zip(r['point1'],r['point2'])]
result={'status':'OFFLINE emulation of pinned SSE2 graph; not a new native contact query','captured_actual_slerp':r,'signed_dot_binary64':sum(a*b for a,b in zip(delta,r['normal1'])),'reported_signed_distance':r['signed_distance'],'native_graph_emulated_slerp_corner_aabb':b1,'native_graph_emulated_nlerp_q':q,'native_graph_emulated_nlerp_c':c,'native_graph_emulated_nlerp_corner_aabb':b2,'ceiling_bottom_binary32':bottom,'slerp_sample_vertical_gap':bottom-b1['max'][1],'nlerp_sample_vertical_gap':bottom-b2['max'][1],'limits':'Single captured first failing sample, not peak reconstruction or whole-trajectory geometry proof. Tiny positive gaps require outward interval confirmation; raw contact guard remains veto. No native Nlerp contact query executed.'}
(p/'pose-comparison.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:result[k]for k in ['signed_dot_binary64','reported_signed_distance','ceiling_bottom_binary32','slerp_sample_vertical_gap','nlerp_sample_vertical_gap']},indent=2))
# Same reviewed helper, only an isolated test append: interval bounds for actual saved SLERP pose and reconstructed NLERP endpoints.
helper=Path('/tmp/epic01-analytic-sweep-proof/helper-adaptive.rs').read_text();i={'c1':r['before_translation'],'c2':r['final_translation'],'q1':r['before_rotation'],'q2':r['final_rotation'],'moving_half':[.45,.18,.18],'fixed_center':r['target_translation'],'fixed_half':[20.,.025,20.],'incoming_fraction':1.,'capability_verified':True}
text='\n#[cfg(test)]mod failure_capture{use super::*;#[test]fn compare_saved_sample(){let i=Input{'+','.join(k+':'+str(v).lower()for k,v in i.items())+'};let q='+str(r['sample_rotation'])+';let c='+str(r['sample_translation'])+';let plane=I::point(i.fixed_center[1]).sub(I::point(i.fixed_half[1])).unwrap();let mut upper=f64::NEG_INFINITY;let mut lower=f64::NEG_INFINITY;for mask in 0..8{let v=std::array::from_fn(|j|I::point(if mask&(1<<j)==0{-i.moving_half[j]}else{i.moving_half[j]}));let y=rotate(q.map(I::point),v).unwrap()[1].add(I::point(c[1])).unwrap();upper=upper.max(y.hi);lower=lower.max(y.lo);}println!("SAVED_SLERP_INTERVAL_GAP [{},{}]",plane.lo-upper,plane.hi-lower);println!("RECONSTRUCTED_ENDPOINT_NLERP_CERT {:?}",certify(i));}}\n'
(p/'captured-helper-probe.rs').write_text(helper+text)
