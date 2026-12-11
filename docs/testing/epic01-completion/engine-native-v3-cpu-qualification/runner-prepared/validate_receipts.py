"""Inspect real probe receipts; distinguish timestamp evidence from ENGINE03 closure."""
import argparse,json,math
from pathlib import Path

def finite(value):
    if isinstance(value,float):return math.isfinite(value)
    if isinstance(value,list):return all(finite(x) for x in value)
    if isinstance(value,dict):return all(finite(x) for x in value.values())
    return True

def check(old,new,old_rows,new_rows,target=1800):
    errors=[]
    for label,s in [('old',old),('new',new)]:
        if s.get('requested_start_tick')!=target or s.get('actual_setup_tick')!=target or not s.get('phase_gate_passed'):
            errors.append(label+': predeclared setup gate failed')
        if s.get('first_fixed_racing_tick') is None:errors.append(label+': no actual fixed Racing tick')
        if s.get('dropped_rows')!=0 or s.get('errors')!=[]:errors.append(label+': incomplete/corrupt collector')
        if not finite(s):errors.append(label+': nonfinite summary')
    if old.get('first_fixed_racing_tick')!=new.get('first_fixed_racing_tick'):errors.append('different actual first Racing tick')
    a=[r for r in old_rows if r.get('setup_tick') is not None];b=[r for r in new_rows if r.get('setup_tick') is not None]
    if not a or len(a)!=len(b):errors.append('different/missing full admitted render-row count')
    first=None;gpu={'old':{},'new':{}}
    for i,(x,y) in enumerate(zip(a,b)):
        for key in ['observed_fixed_tick','virtual_elapsed_s','phase','race_elapsed','settings']:
            if x.get(key)!=y.get(key) and first is None:first={'admitted_observation_index':i,'field':key,'old':x.get(key),'new':y.get(key)}
        for label,row in [('old',x),('new',y)]:
            if not finite(row):errors.append(label+': nonfinite observed row');continue
            settings=row.get('settings')or{}
            if not (settings.get('window')or{}).get('focused'):errors.append(label+': no focused actual game window')
            if not any(c.get('active')and c.get('projection',{}).get('kind')=='perspective' for c in settings.get('cameras',[])):errors.append(label+': no active actual perspective game camera')
            if row.get('readiness',{}).get('ready') is not True:errors.append(label+': full admitted stream contains unready geometry/pipelines')
            if not (row.get('hardware')or{}).get('timestamp_query_supported'):errors.append(label+': device timestamp support unavailable')
            for sample in row.get('new_gpu_measurements',[]):
                if not str(sample.get('path','')).endswith('/elapsed_gpu') or not isinstance(sample.get('device_timestamp_elapsed_ms'),(int,float)):
                    errors.append(label+': malformed actual GPU measurement');continue
                gpu[label].setdefault(sample['path'],[]).append(sample['device_timestamp_elapsed_ms'])
    if first:errors.append('actual phase/settings mismatch; first retained')
    common=sorted(set(gpu['old'])&set(gpu['new']))
    if not common:errors.append('no common actual GPU timestamp paths in admitted stream')
    hardware_fields=['adapter_name','vendor','device','driver','driver_info','backend']
    if a and b:
        for key in hardware_fields:
            if (a[0].get('hardware')or{}).get(key) is None or (b[0].get('hardware')or{}).get(key) is None: errors.append('missing actual hardware/backend: '+key)
            if (a[0].get('hardware')or{}).get(key)!=(b[0].get('hardware')or{}).get(key):errors.append('different actual hardware/backend: '+key)
    return {'actual_phase_settings_readiness_fences_pass':not errors,'errors':sorted(set(errors)),
            'first_phase_settings_difference':first,'actual_gpu_valid_counts':{label:{p:len(v) for p,v in paths.items()}for label,paths in gpu.items()},
            'common_gpu_paths':common,'gpu_submission_frame_attribution':'unavailable; no per-view/source-frame completeness or summed full-GPU-frame claim',
            'engine03_complete':False,'performance_gain_claim':False}

def self_test():
    s={'requested_start_tick':1800,'actual_setup_tick':1800,'phase_gate_passed':True,'first_fixed_racing_tick':1801,'dropped_rows':0,'errors':[]}
    r={'setup_tick':1800,'observed_fixed_tick':1801,'virtual_elapsed_s':30.,'phase':'Racing','race_elapsed':0.,'settings':{'resolution':[1280,720],'window':{'focused':True},'cameras':[{'active':True,'projection':{'kind':'perspective'}}]},'readiness':{'ready':True},'hardware':dict(timestamp_query_supported=True,adapter_name='synthetic',vendor=1,device=2,driver='synthetic',driver_info='synthetic',backend='Vulkan'),'new_gpu_measurements':[{'path':'render/opaque/elapsed_gpu','device_timestamp_elapsed_ms':1.2}]}
    assert check(s,s,[r],[r])['actual_phase_settings_readiness_fences_pass']
    assert not check(s,dict(s,actual_setup_tick=1802),[r],[r])['actual_phase_settings_readiness_fences_pass']
    assert not check(s,s,[r],[dict(r,settings={'resolution':[800,600]})])['actual_phase_settings_readiness_fences_pass']
    assert not check(s,s,[r],[dict(r,readiness={'ready':False})])['actual_phase_settings_readiness_fences_pass']
    assert not check(s,s,[dict(r,new_gpu_measurements=[])],[dict(r,new_gpu_measurements=[])])['actual_phase_settings_readiness_fences_pass']
    assert not check(s,dict(s,dropped_rows=1),[r],[r])['actual_phase_settings_readiness_fences_pass']
    return {'synthetic_controls_passed':6,'native_runs':0}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--old',type=Path);p.add_argument('--new',type=Path);p.add_argument('--out',type=Path);p.add_argument('--self-test',action='store_true');a=p.parse_args()
    if a.self_test:print(json.dumps(self_test()))
    elif a.old and a.new:
        load=lambda d:json.loads((d/'summary.json').read_text())
        rows=lambda d:[json.loads(x)for x in (d/'samples.jsonl').read_text().splitlines()]
        result=check(load(a.old),load(a.new),rows(a.old),rows(a.new));text=json.dumps(result,indent=2)+'\n'
        if a.out:
            with a.out.open('x')as f:f.write(text)
        else:print(text,end='')
        raise SystemExit(0 if result['actual_phase_settings_readiness_fences_pass']else 1)
    else:p.error('use --self-test or --old/--new')
