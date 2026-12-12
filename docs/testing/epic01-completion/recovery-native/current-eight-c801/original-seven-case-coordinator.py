"""Original c801 recovery cases, serial/fail-fast; no timing or universal recovery claim."""
from pathlib import Path
import hashlib,json,subprocess,sys
R=Path('/home/imad/Documents/ChatGPT/RoadRash')
F=R/'output/testing/epic01-native-source-c8010d9b'
O=R/'output/testing/epic01-recovery-c801-current-matrix-attempt01'
O.mkdir(exist_ok=False)
helper=F/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'
att=F/'docs/testing/epic01-completion/completion-corrections-standing-skin-local-binary.json'
source=F/'docs/testing/epic01-completion/completion-corrections-attempt13-phase2/checks.json'
cases=[{'track':t,'baseline':b,'status':'UNRUN'} for t,b in [('city',True),('hills',False),('hills',True),('metro',False),('metro',True),('valley',False),('valley',True)]]
m={'source_sha256':'c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557','binary_sha256':'d49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65','scope':'seven ORIGINAL remaining smoke cases; earlier fresh City default remains separately recorded; no rescue/retry/new thresholds','earlier_city_default':'city-first-live-c801-attempt01, original helper passed/native0 before this plan','helper_sha256':hashlib.sha256(helper.read_bytes()).hexdigest(),'attestation_sha256':hashlib.sha256(att.read_bytes()).hexdigest(),'source_receipt_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),'concurrency':'No other native; isolated historical G jobs1 CPU qualification may overlap; functional-only, no quiet cost/FPS/GPU timestamp inference','cases':cases,'all_seven_passed':False}
def save():(O/'matrix.json').write_text(json.dumps(m,indent=2)+'\n')
save()
for c in cases:
 assert hashlib.sha256(helper.read_bytes()).hexdigest()==m['helper_sha256']
 c['tag']='current-c801-'+c['track']+('-baseline' if c['baseline'] else '-default')
 cmd=[sys.executable,str(helper),'--mode','smoke','--track',c['track'],'--tag',c['tag'],'--attestation',str(att),'--source-receipt',str(source),'--binary',str(F/'road-dash'),'--execute']
 if c['baseline']:cmd.append('--baseline')
 c.update(status='RUNNING',command=cmd);save()
 print('ORIGINAL_RECOVERY_CASE',c['track'],c['baseline'],flush=True)
 c['helper_exit_code']=subprocess.run(cmd,cwd=F).returncode
 c['status']='PASS' if c['helper_exit_code']==0 else 'FAIL'
 save()
 if c['helper_exit_code']!=0:
  m['stopped_reason']='First original case failed; remaining UNRUN, no automatic retry';save();raise SystemExit(1)
m['all_seven_passed']=True;save();print('ALL_SEVEN_ORIGINAL_CASES_PASS',flush=True)
