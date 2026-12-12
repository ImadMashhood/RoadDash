from pathlib import Path
import hashlib,json,os,subprocess,sys,time
R=Path('/home/imad/Documents/ChatGPT/RoadRash');H=R/'output/testing/epic01-allmap-lod-100fps';D=H/'native-source07-eight01';D.mkdir(exist_ok=False);(D/'temp').mkdir()
attest=H/'source07-release-attestation.json';source=H/'checks-source07-attempt01/source.json';a=json.loads(attest.read_text());binary=Path(a['binary']);assert hashlib.sha256(binary.read_bytes()).hexdigest()==a['binary_sha256']
report={'status':'RUNNING','source_manifest_sha256':a['source_manifest_sha256'],'binary_sha256':a['binary_sha256'],'plan':[{'track':t,'baseline':b}for t in ['hills','metro','valley','city']for b in [False,True]],'cases':[],'performance_claim':False,'scheduling':'Exclusive GPU; CPU compilers may be concurrent. All eight original fresh cases are independent; continue after a failure without changing its verdict.','start':time.time()}
def save():(D/'SUMMARY.json').write_text(json.dumps(report,indent=2)+'\n')
save();env=os.environ.copy();env['TMPDIR']=str(D/'temp')
for case in report['plan']:
 track=case['track'];base=case['baseline'];key=track+('-baseline'if base else'-default');tag='dec10-source07-eight01';label='epic01-'+tag+'-'+track+('-recovery-baseline'if base else'-recovery-default');out=R/'docs/testing/epic01-completion/recovery-native'/label
 cmd=[sys.executable,str(R/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'),'--mode','smoke','--track',track,'--tag',tag,'--attestation',str(attest),'--source-receipt',str(source),'--binary',str(binary),'--execute']
 if base:cmd+=['--baseline']
 entry={'key':key,'command':cmd,'status':'RUNNING','execution':str(out/'execution.json'),'start':time.time()};report['cases'].append(entry);save();print('NATIVE_BEGIN',key,flush=True)
 with(D/(key+'.txt')).open('w')as stream:process=subprocess.run(cmd,cwd=R,env=env,stdout=stream,stderr=subprocess.STDOUT)
 entry.update(exit_code=process.returncode,status='PASS'if process.returncode==0 else'FAIL',wall_seconds=time.time()-entry['start']);save();print('NATIVE_END',key,process.returncode,flush=True)
report['status']='PASS'if all(c['status']=='PASS'for c in report['cases'])else'FAIL';report['wall_seconds']=time.time()-report['start'];save();print('NATIVE_EIGHT_DONE',report['status'],flush=True)
