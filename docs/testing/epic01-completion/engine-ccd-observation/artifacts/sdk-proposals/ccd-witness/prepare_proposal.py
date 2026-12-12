from pathlib import Path
import json,hashlib,difflib
P=Path(__file__).resolve().parent;O=P.parents[1];BASE=O/'new9a-stage-e-joint-order';prefix=Path('vendor/rapier3d-0.36.1/src/dynamics');changes={}
module=prefix/'ccd_raw_probe.rs';changes[module]=(None,(P/'ccd_raw_probe.rs').read_text())
f=prefix/'mod.rs';before=(BASE/f).read_text();after=before+'\n// Private historical qualification diagnostic, absent unless explicitly started.\n#[cfg(all(feature = "std", feature = "dim3"))]\npub mod ccd_raw_probe;\n';changes[f]=(before,after)
f=prefix/'ccd/sweeps.rs';before=(BASE/f).read_text();s=before
cfg='#[cfg(all(feature = "std", feature = "dim3"))]'
s=s.replace('use crate::alloc_prelude::*;',f'use crate::alloc_prelude::*;\n{cfg}\nuse crate::dynamics::ccd_raw_probe as trace;',1)
needle='    let target_pose = target_collider_pose(co2, rb2);';assert s.count(needle)==1
s=s.replace(needle,needle+f'\n    {cfg}\n    if trace::enabled() {{ trace::record(trace::Event::PairTargetPose {{ pair: trace::pair_id(), pose: target_pose }}, 3); }}',1)
needle='''            sweep_time_of_impact(
                target_proxy,
                &target_sweep,
                &sub.proxy,
                &sub.sweep,
                max_fraction,
                linear_slop,
            )''';assert s.count(needle)==1
s=s.replace(needle,'''            let output = '''+needle.strip()+''';
            '''+cfg+'''
            if trace::enabled() { trace::record(trace::Event::Proxy {
                pair: trace::pair_id(), fast: trace::Proxy::capture(&sub.proxy), target: trace::Proxy::capture(target_proxy),
                fast_sweep: sub.sweep, target_sweep, max_fraction, slop: linear_slop, output,
            }, 4); }
            output''',1)
needle='''            sweep_time_of_impact_composite(
                shape2,
                target_pose,
                fast_desc,
                one_sided,
                is_pseudo,
                max_fraction,
                linear_slop,
            )?''';assert s.count(needle)==1
s=s.replace(needle,'''            let output = '''+needle.strip()[:-1]+''';
            '''+cfg+'''
            if trace::enabled() { trace::record(trace::Event::Composite {
                pair: trace::pair_id(), fast: trace::Proxy::capture(&sub.proxy), sweep: sub.sweep,
                target_pose: *target_pose, local_centroid: sub.local_centroid, min_extent: sub.min_extent,
                one_sided, pseudo: is_pseudo, max_fraction, slop: linear_slop, output,
            }, 5); }
            output?''',1)
needle='''    if dt == 0.0 {
        return None;
    }''';assert s.count(needle)==1
s=s.replace(needle,'''    if dt == 0.0 {
        '''+cfg+'''
        if trace::enabled() { trace::record(trace::Event::NonlinearZeroDt { pair: trace::pair_id() }, 6); }
        return None;
    }''',1)
needle='''    let hit = dispatcher
        .cast_shapes_nonlinear(''';assert s.count(needle)==1
s=s.replace(needle,'''    let raw_hit = dispatcher
        .cast_shapes_nonlinear(''',1)
needle='''        )
        .ok()??;

    let fraction = hit.time_of_impact / dt;''';assert s.count(needle)==1
s=s.replace(needle,'''        );
    '''+cfg+'''
    if trace::enabled() { trace::record(trace::Event::Nonlinear {
        pair: trace::pair_id(), fast_motion: motion1, target_motion: motion2,
        start_time: 0.0, end_time: dt, stop_at_penetration: is_pseudo,
        result: raw_hit.as_ref().map(|value| *value).map_err(|_| ()),
    }, 6); }
    let hit = raw_hit.ok()??;

    let fraction = hit.time_of_impact / dt;''',1)
needle='''    let rb1 = &bodies[handle];
    let mut fraction: Real = 1.0;''';assert s.count(needle)==1
s=s.replace(needle,'''    let rb1 = &bodies[handle];
    '''+cfg+'''
    let _trace_body = if trace::enabled() {
        let id = trace::id();
        trace::record(trace::Event::BodyBegin { id, body: handle, start: rb1.pos.position,
            end: end_body_pose, dt, slop: linear_slop, record_pseudo: pseudo_mode == PseudoHitMode::Record }, 1);
        Some(trace::Guard::body(id))
    } else { None };
    let mut fraction: Real = 1.0;''',1)
needle='''            // Never-swept shape (mesh, heightfield, polyline, voxels): no CCD.
            continue;''';assert s.count(needle)==1
s=s.replace(needle,'''            // Never-swept shape (mesh, heightfield, polyline, voxels): no CCD.
            '''+cfg+'''
            if let Some(body) = trace::body_id() { trace::record(trace::Event::NeverSwept { body, collider: *ch1 }, 7); }
            continue;''',1)
needle='''            if let Some(hit_fraction) = cast_collider_pair(''';assert s.count(needle)==1
s=s.replace(needle,'''            '''+cfg+'''
            let trace_id = trace::enabled().then(trace::id);
            '''+cfg+'''
            let _trace_pair = trace_id.map(|id| {
                trace::record(trace::Event::PairBegin { id, body: trace::body_id(), fast: *ch1, target: ch2,
                    fast_body: handle, target_body: bh2, fast_user_data: co1.user_data, target_user_data: co2.user_data,
                    fast_shape: co1.shared_shape().clone(), target_shape: co2.shared_shape().clone(),
                    fast_start: start, fast_end: end, target_current_pose: co2.pos.0,
                    max_fraction: fraction, dt, slop: linear_slop, pseudo: is_pseudo }, 2);
                trace::Guard::pair(id)
            });
            let cast_result = cast_collider_pair(''',1)
needle='''                is_pseudo,
            ) {
                if is_pseudo {''';assert s.count(needle)==1
s=s.replace(needle,'''                is_pseudo,
            );
            '''+cfg+'''
            if let Some(id) = trace_id { trace::record(trace::Event::PairEnd { id, accepted_fraction: cast_result }, 3); }
            if let Some(hit_fraction) = cast_result {
                if is_pseudo {''',1)
needle='''    BodyContinuousResult {
        handle,
        fraction,
        pseudo_hits,
    }
}''';assert s.count(needle)==1
s=s.replace(needle,'''    '''+cfg+'''
    if let Some(id) = trace::body_id() { trace::record(trace::Event::BodyEnd { id, fraction, pseudo_hits: pseudo_hits.len() }, 1); }
    BodyContinuousResult {
        handle,
        fraction,
        pseudo_hits,
    }
}''',1)
changes[f]=(before,s)
patch=''
for f,(before,after)in changes.items():
 patch+=''.join(difflib.unified_diff((before or '').splitlines(True),after.splitlines(True),fromfile='/dev/null'if before is None else'a/'+str(f),tofile='b/'+str(f)))
(P/'actual-ccd-witness.patch').write_text(patch)
for f,(_before,after) in changes.items():
 q=P/'parse-only-overlay'/f;q.parent.mkdir(parents=True,exist_ok=True);q.write_text(after)
h=lambda b:hashlib.sha256(b).hexdigest();pins={'status':'PRIVATE_PROPOSAL_UNAPPLIED_UNCOMPILED','base_E_source_sha256':'bab914def2378cc99170ff44012263b038dd42ea598f12f3f6dde24b1545354b','base_E_binary_sha256':'0c877c08d7b19dc532d4c9c061792004d8758f5270f60bb74ecd824689d71169','patch_sha256':h(patch.encode()),'changes':{str(f):{'before_sha256':None if a is None else h(a.encode()),'proposed_sha256':h(b.encode())}for f,(a,b)in changes.items()}}
(P/'PINS.json').write_text(json.dumps(pins,indent=2)+'\n');print(json.dumps({'patch_sha256':pins['patch_sha256'],'existing_files_changed':2,'helper_files_added':1,'status':pins['status']}))
