from pathlib import Path
import json,hashlib,subprocess,sys,datetime
P=Path(__file__).resolve().parent;R=Path('/home/imad/Documents/ChatGPT/RoadRash');B=R/'output/testing/epic01-engine03-cpu-qualification';summary=json.loads((B/'native-next/v3-cpu/SUMMARY.json').read_text());shared=hashlib.sha256((P/'shared-qualification.json').read_bytes()).hexdigest();records=[]
for key,root,ref in [('old','old3732','3732f179c6885e848960d3a5424e08a34ad27650'),('G','new9a-stage-g-main-policy','9a6618ebdd414f4471daf14fd938f9c892ab8e11')]:
 s=summary['profiles'][key];cmd=[sys.executable,str(P/'seal_profile.py'),'--root',str(B/'native-next/overlay-v3-api1'/root),'--binary',s['binary'],'--base-ref',ref,'--repo-root',str(R),'--toolchain','1.97.1','--target-cpu','x86-64','--shared-qualification-sha256',shared,'--qualification-report',str(P/(key+'-cpu-qualification.json')),'--out',str(P/(key+'-native-seal.json'))];r={'key':key,'command':cmd,'started':datetime.datetime.now(datetime.timezone.utc).isoformat()};print('SEAL_START',key,flush=True)
 with(P/(key+'-seal.log')).open('w')as log:r['exit']=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT).returncode
 records.append(r);(P/'SEAL_COMMANDS.json').write_text(json.dumps(records,indent=2)+'\n');assert r['exit']==0
 d=json.loads((P/(key+'-native-seal.json')).read_text());assert d['profile_qualified']is True and d['source_manifest_sha256']==s['source_sha256']and d['binary_sha256']==s['binary_sha256'];print('SEAL_PASS',key,flush=True)
