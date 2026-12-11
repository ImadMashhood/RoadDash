"""Read-only preservation control, not a rewritten physics/camera acceptance."""
import hashlib,json
from pathlib import Path
BASELINE = Path(__file__).with_name('prelanding-baselines.json')
def compare(case,hz,expected_sha):
    data=BASELINE.read_bytes()
    if hashlib.sha256(data).hexdigest()!=expected_sha:
        return {'passed':False,'error':'predeclared baseline hash changed; no retry/rephase'}
    original=json.loads(data)['cases'][str(hz)]
    left=original['original_fixed_rows_1through75']
    right=[r for r in case.get('fixed_samples',[])if 1<=r.get('active_tick',0)<=75]
    differences=[]
    for i,(a,b)in enumerate(zip(left,right)):
        changed=[k for k in a if k!='tick' and a.get(k)!=b.get(k)]
        if changed:differences.append({'index':i,'original_active_tick':a.get('active_tick'),'new_active_tick':b.get('active_tick'),'fields':changed})
    return {'passed':len(left)==75 and len(right)==75 and not differences and case.get('event_active_tick')==original['first_genuine_landing_active_tick'],'compared_original_fields_through_active_tick':75,
            'excluded_only':'absolute tick; no rephasing/search','original_row_count':len(left),'new_row_count':len(right),
            'original_raw_case':original['original_raw_case'],'original_raw_case_sha256':original['original_raw_case_sha256'],
            'differences':differences,'original_landing_active_tick':original['first_genuine_landing_active_tick'],
            'new_landing_active_tick':case.get('event_active_tick'),
            'limits':'preserves recorded original flight fields; not full solver/hidden-body equality'}
