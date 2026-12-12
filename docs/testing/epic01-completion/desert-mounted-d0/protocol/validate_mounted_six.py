"""Original scoped mounted contracts; actual raw samples and acknowledged PNGs."""
import json, math
from pathlib import Path
from PIL import Image
from fences import sha
CASES=[dict(index=i,route=r,station=s,label=f'mount-{i}-route{r}-{s}',ticks=1500 if i<8 else 480,shots=[0,375,750,1125,1500]if i<8 else[0,480],crossing=i<8)for i,r,s in[(9,0,10600),(8,0,9550),(10,0,11600),(5,0,6060),(6,1,6820),(7,0,7740)]]
def need(v,s):
    if not v:raise ValueError(s)
def number(x):return type(x)in(int,float)and math.isfinite(x)
def vector(x,n):return isinstance(x,list)and len(x)==n and all(number(v)for v in x)
def reference(path):return dict(path=str(path),bytes=path.stat().st_size,sha256=sha(path))
def read_raw(report,key,captures):
    ref=report[key];p=Path(ref['file']).resolve();need(p.is_relative_to(captures.resolve()),key+' escapes owned captures');need(p.is_file()and p.stat().st_size==ref['bytes'],key+' missing/size mismatch');return json.loads(p.read_text()),reference(p)
def active(actor,case):
    need(actor.get('mounted_index')==case['index'],'wrong mounted identity')
    need(actor.get('npc_active')is True and actor.get('has_collider')is True and actor.get('collider_disabled')is False and actor.get('body_disabled')is False,'inactive/disabled selected mount')
    need(type(actor.get('entity'))is int and vector(actor.get('pose',{}).get('position'),3),'invalid selected actor pose');return actor['entity']
def validate(report,captures,case):
    label=case['label'];ticks=case['ticks']
    need(report.get('errors')==[],'native observer errors')
    need(report.get('stage_selection')=={'Ok':label},'wrong original selector')
    need(report.get('independent_stage_completed')is True and report.get('observer_scope_completed')is True,'independent stage incomplete')
    need(report.get('full_plan_completed')is False and report.get('observer_plan_completed')is False and report.get('selected_scope')=='independent_single_stage','invalid full-plan/scope')
    outcomes=report.get('outcomes',[]);need(len(outcomes)==1 and outcomes[0].get('label')==label and outcomes[0].get('observed')is True,'wrong/missing native outcome');o=outcomes[0]
    need(type(o.get('begin_tick'))is int and type(o.get('end_tick'))is int and o['end_tick']-o['begin_tick']>=ticks,'native interval incomplete')
    h=o.get('sampled_native_hoof_geometry',{});need(h.get('samples')==ticks and h.get('expected_samples')==ticks and h.get('current_mesh_graph_samples_clear')==ticks,'actual hoof count mismatch')
    need(h.get('consecutive_fixed_ticks')is True and h.get('discrete_current_geometry_complete')is True and h.get('first_error')is None,'actual hoof summary incomplete')
    need(number(h.get('max_signed_render_deficit_m'))and h['max_signed_render_deficit_m']<=0,'actual hoof summary penetration')
    aggregate=report.get('sampled_native_hoof_evidence',{});need(aggregate.get('selected_mounted_stages')==1 and aggregate.get('expected_samples')==ticks and aggregate.get('raw_row_count')==ticks and aggregate.get('sampled_current_geometry_complete')is True and report.get('animated_hoof_acceptance')is True,'native sampled hoof aggregate incomplete')
    if case['crossing']:
        c=o.get('cycle',{});need(isinstance(c,dict),'crossing cycle absent')
        need(c.get('observed_full_active_cycle')is True and c.get('uninterrupted_active')is True and c.get('moved_both_directions')is True and c.get('animated_hoof_acceptance')is True,'crossing original cycle failed')
        need(c.get('route')==case['route']and c.get('station')==case['station']and c.get('nominal_period_s')==25 and type(c.get('consecutive_fixed_rows'))is int and c['consecutive_fixed_rows']>=1500 and c.get('visible_gap_render_frames')==0,'crossing identity/count/gap failed')
        need(number(c.get('min_across_m'))and number(c.get('max_across_m'))and c['min_across_m']<0<c['max_across_m'],'crossing direction extrema missing')
        # Native observed_full_active_cycle also enforces min<-actual Track half-width/max>half-width.
    else:need(o.get('cycle')is None,'scenic incorrectly claims full crossing cycle')
    bindings,identity_ref=read_raw(report,'native_hoof_mesh_identities_raw',captures);bind=bindings.get('bindings',[]);need(len(bind)==1 and bind[0].get('mounted_index')==case['index'],'current mesh source binding wrong');bind=bind[0]
    meshes=bind.get('mesh_bindings',[]);need(len(meshes)==4 and {m['leg']for m in meshes}==set(range(4))and len({m['lower']for m in meshes})==4 and len({m['upper']for m in meshes})==4,'four actual mesh identities missing')
    need(all(type(m.get('triangle_count'))is int and m['triangle_count']>0 and m.get('geometry_fnv1a64')==bind.get('canonical_geometry_fnv1a64')for m in meshes),'actual mesh/canonical geometry differs')
    rows,hoof_ref=read_raw(report,'native_hoof_observations_raw',captures);need(len(rows)==ticks,'actual raw hoof row count wrong');prev=None;positions=[];maximum=-math.inf
    for r in rows:
        need(r.get('stage')==label and type(r.get('tick'))is int and o['begin_tick']<=r['tick']<=o['end_tick'],'hoof row stage/tick wrong')
        need(prev is None or r['tick']==prev+1,'raw hoof ticks gap/duplicate');prev=r['tick'];need(not r.get('error'),'raw hoof error')
        v=r.get('actual_native_hoof_geometry',{});d=v.get('max_signed_render_deficit_m');need(number(d)and d<=0 and v.get('all_current_triangles_clear')is True,'actual raw hoof intersects support');maximum=max(maximum,d)
        need(v.get('worst_foot',{}).get('entity')in {m['lower']for m in meshes},'raw worst foot lost actual identity')
        need(len(v.get('actual_leg_graphs',[]))==4 and {g['leg']for g in v['actual_leg_graphs']}==set(range(4)),'actual four leg graphs absent')
        for g in v['actual_leg_graphs']:
            for limb in ['upper','lower']:need(len(g[limb])==2 and vector(g[limb][0],3)and vector(g[limb][1],4),'nonfinite local graph')
        need(vector(v.get('root',{}).get('position'),3)and vector(v['root'].get('rotation_xyzw'),4),'invalid actual root');positions.append(v['root']['position'])
    need(maximum==h['max_signed_render_deficit_m'],'summary/raw maximum differs')
    movement=max(math.dist(positions[0],p)for p in positions);need(movement>0,'actual selected root did not move')
    acks=report.get('capture_acknowledgements',[]);need(len(acks)==len(case['shots']),'wrong original capture count');images=[]
    bits=report.get('loss_mask_bits',{});enforced=0
    for key in ['scene_not_ready','target_not_ready','acknowledgement_dimensions_mismatch']:need(type(bits.get(key))is int,key+' native mask unavailable');enforced|=bits[key]
    for a,shot in zip(acks,case['shots']):
        request=a.get('request',{});ack=a.get('acknowledgement');need(a.get('ready_through_ack')is True and isinstance(ack,dict),'capture readiness/ack failed')
        need(request.get('label')==label and number(request.get('stage_age_ticks'))and request['stage_age_ticks']>=shot,'capture scheduled stage differs')
        need(active(request.get('source_actor',{}),case)==bind['root'],'capture actor generation differs')
        need(request.get('fast_detailed_equivalence')is True,'native fast/detailed gate failed')
        trace=a.get('readiness_trace',{});need(type(trace.get('observed_loss_mask'))is int and trace['observed_loss_mask']&enforced==0,'scene/target/dimension readiness lost')
        need(type(ack.get('tick'))is int and ack['tick']>=request['tick'],'ACK precedes capture')
        p=Path(a['file']).resolve();need(p.is_relative_to(captures.resolve())and p.is_file()and p.stat().st_size>0,'PNG missing/outside owned folder')
        with Image.open(p)as im:im.load();need(im.width==ack['width']and im.height==ack['height']and im.width>0 and im.height>0,'PNG/ACK decode dimensions differ')
        images.append(reference(p))
    need(len({p['path']for p in images})==len(images),'duplicate PNG')
    need(len(list(captures.glob('*.png')))==len(images),'unacknowledged/extra PNG')
    census,census_ref=read_raw(report,'census_observations_raw',captures);selected=[]
    for r in census:
        if o['begin_tick']<=r.get('tick',-1)<=o['end_tick']:
            actors=[m for m in r.get('mounts',[])if m.get('mounted_index')==case['index']];need(len(actors)==1,'selected census identity missing');need(active(actors[0],case)==bind['root'],'census generation differs');selected.append(actors[0])
    need(len(selected)>=2,'active target motion census absent')
    if case['crossing']:
        fixed,fixed_ref=read_raw(report,'fixed_crossing_observations_raw',captures);need(len(fixed)==c['consecutive_fixed_rows'] and len(fixed)>=1500,'actual crossing raw samples missing')
        need(all(r.get('mounted_index')==case['index']and r.get('active')is True for r in fixed),'actual crossing raw inactive/wrong identity')
        need(all(type(r.get('tick'))is int for r in fixed)and all(b['tick']==a['tick']+1 for a,b in zip(fixed,fixed[1:])),'crossing raw tick gap')
        across=[r.get('across_m')for r in fixed];need(all(number(x)for x in across) and min(across)==c['min_across_m'] and max(across)==c['max_across_m'],'crossing raw extrema mismatch')
        need(any(b>a for a,b in zip(across,across[1:]))and any(b<a for a,b in zip(across,across[1:])),'crossing raw both-direction motion absent')
    else:fixed_ref=None
    return dict(passed=True,case=case,images=images,raw_references=[identity_ref,hoof_ref,census_ref]+([fixed_ref]if fixed_ref else[]),actual_hoof_samples=ticks,maximum_signed_deficit_m=maximum,observed_movement_from_first_m=movement,active_census_rows=len(selected),pixel_review='PENDING',continuous_or_whole_oval_proof=False,full_plan=False,human_or_performance_approval=False)
