"""Lightweight reuse of existing frame-review HTML; no image reads/copies or raw-pose load."""
from pathlib import Path
import ast,hashlib,html,json
source=Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-camera-e07-v2-native-six')
out=Path(__file__).resolve().parent
helper=Path('/home/imad/Documents/ChatGPT/RoadDash-camera-epic01-1c993ffe/camera-evidence/v2-runner-frozen-attempt01/review_frames.py')
template=next(n.value for n in ast.walk(ast.parse(helper.read_text()))if isinstance(n,ast.Constant)and isinstance(n.value,str)and n.value.startswith('<!doctype html>'))
manifest={'scope':'Actual480PNGs/case, no generated/interpolated/copied images; existing root image/pose validation reused, only existence/size/pin correspondence checked here','review_helper':str(helper),'review_helper_sha256':hashlib.sha256(helper.read_bytes()).hexdigest(),'playback':'24fps explicitly slow inspection, NOT physical120/144Hz playback','human_approval':False,'physical_refresh_claim':False,'P04_004_complete':False,'cases':[]}
for hz in [120,144]:
 for name in ['turn','impact','jump']:
  folder=source/f'{name}-{hz}';execution_path=folder/'execution.json';case_path=folder/'camera.json.case.json';execution=json.loads(execution_path.read_text());case=json.loads(case_path.read_text());acks=sorted(case['acknowledgements'],key=lambda x:x['requested_frame']);pins=execution['validation']['frame_manifest'];assert len(acks)==480 and len(pins)==480
  assert {a['requested_frame']for a in acks}==set(range(1,481));assert len({a['probe_frame']for a in acks})==480
  indexed={p['requested_frame']:p for p in pins};samples={r['tick']:r for r in case['fixed_samples']};frames=[]
  for ack in acks:
   image=Path(ack['path']);pin=indexed[ack['requested_frame']];assert image.resolve()==Path(pin['path']).resolve()and image.is_file()and image.stat().st_size==pin['bytes']and pin['bytes']>0
   assert pin['probe_frame']==ack['probe_frame']and pin['tick']==ack['requested_tick']
   frames.append({'src':image.resolve().as_uri(),'request':ack,'observed':None,'focus_audit':{'prior_full_validation_max_error_m':execution['validation']['focus_anchor_max_error_m'],'note':'Existing frozen validator result; raw camera/history/body tables linked separately, not loaded or recomputed in this light viewer'},'actual_fixed_sample':samples.get(ack['requested_tick'])})
  first_crash=next((r for r in case['fixed_samples']if r['recovery']!='Riding'),None);active_min=min(a['requested_active_tick']for a in acks);active_max=max(a['requested_active_tick']for a in acks);landing_frames=[a['requested_frame']for a in acks if a['requested_tick']==case.get('landing_tick')]
  scope={'case':name,'software_clock_hz':hz,'whole15s_functional_verdict':'PASS'if execution['passed_functional_only']else'FAIL','native_exit_code':execution['native_exit_code'],'errors':execution['validation']['errors'],'image_count':480,'captured_active_ticks':[active_min,active_max],'event_active_tick':case['event_active_tick'],'landing_global_tick':case.get('landing_tick'),'landing_requested_frames':landing_frames,'first_later_crash':first_crash,'first_crash_outside_captured_window':first_crash is not None and first_crash['active_tick']>active_max,'final_stage':case['fixed_samples'][-1]['recovery'],'capture_complete':case['capture_complete'],'human_readability_approved':False,'physical_refresh_claim':False,'execution_sha256':hashlib.sha256(execution_path.read_bytes()).hexdigest(),'case_sha256':hashlib.sha256(case_path.read_bytes()).hexdigest(),'execution':str(execution_path),'case_receipt':str(case_path),'raw_camera':str(folder/'camera.json'),'image_hashes':pins}
  caption=f"{name} {hz}Hz SOFTWARE clock — WHOLE15s {scope['whole15s_functional_verdict']} —24fps SLOW REVIEW"
  if name=='jump':caption+=f"; clean first landing active75, later crash active295 OUTSIDE captured0–{active_max}; full-caseFAIL preserved"
  page=template.replace('HEADING',html.escape(caption)).replace('DATA',json.dumps(frames).replace('<','\\u003c'))
  page=page.replace('Playback is 24 frames/s for inspection;','Playback is24frames/s SLOW inspection (not120/144Hz hardware);')
  page=page.replace('const r=f.observed;','const r=f.observed;')
  page=page.replace('request:f.request,tick:', 'request:f.request,actual_fixed_sample:f.actual_fixed_sample,prior_focus_audit:f.focus_audit,tick:')
  banner='<p><b>Whole15s '+scope['whole15s_functional_verdict']+'</b>. '+html.escape('Captured clean landing does NOT override later-crash failure. Cause is unrecorded; no collision-identity inference.'if name=='jump'else'Functional receipt only; no human no-jitter/readability approval.')+'</p><p>Light viewer uses actual ACK timing and existing PNG hash pins; full pose/body-bit data remains in the linked original raw receipt. No missing-frame substitution.</p>'
  page=page.replace('<p id="status">',banner+'<p id="status">')
  filename=f'{name}-{hz}.html';(out/filename).write_text(page);scope['viewer']=filename;manifest['cases'].append(scope)
(out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
links=''.join(f"<li><a href='{c['viewer']}'>{html.escape(c['case'])} {c['software_clock_hz']} softwareHz — whole15s {c['whole15s_functional_verdict']}</a>;480 real PNGs; captured active ticks {c['captured_active_ticks']}</li>"for c in manifest['cases'])
(out/'index.html').write_text("<!doctype html><meta charset='utf-8'><title>Actual camera V2 review</title><style>body{font:18px system-ui;background:#181b22;color:#eff3f8;margin:30px}a{color:#8ecbff}li{margin:16px 0}</style><h1>Actual V2 camera frames</h1><p>4 functional PASS,2 whole15s jump FAIL. All six retain480 actual PNGs. Jump landing at active75 is captured clean; later crash at295 lies outside those clips and keeps both failures intact.</p><p><b>24fps slow review only. No physical120/144Hz, human readability or automatic no-jitter approval.</b> No images were copied, generated or interpolated. Original execution/case/image hashes are retained in manifest.json.</p><ul>"+links+"</ul><p><a href='manifest.json'>Artifact manifest and raw paths</a></p>")
print('Prepared6actual frame viewers;2880 original PNG references;0image reads/copies;4PASS/2FAIL retained')
