"""Run one opt-in acceptance scenario against an immutable explicit binary."""
import argparse,datetime,hashlib,json,os,re,subprocess,time
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--binary',type=Path,required=True);p.add_argument('--sha256',required=True);p.add_argument('--tag',required=True);p.add_argument('--case',choices=['escape-retry','sealed-escape-retry','following-visibility'],required=True);a=p.parse_args()
root=Path('/home/imad/Documents/ChatGPT/RoadRash');binary=a.binary.resolve()
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
assert digest(binary)==a.sha256
folder=root/'output/testing/epic01-completion'/f'{a.tag}-{a.case}'
folder.mkdir(parents=True,exist_ok=False)
out=root/'docs/testing/epic01-completion/ai'/(a.tag+'-targeted-native');out.mkdir(parents=True,exist_ok=True)
env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')}
env.update(ROADDASH_NATIVE_ACCEPTANCE=a.case,ROADDASH_TRACK='hills',ROADDASH_RACE_SEED='25',ROADDASH_CAPTURE_STANDUP_FAILURE='1',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_SETTINGS=str(folder/'settings.json'),ROADDASH_LOG_DIR=str(folder/'performance'),RUST_LOG='warn,bevy_render::renderer=info')
cmd=[str(binary),'--smoke-test'];start=time.monotonic()
with(folder/'native.txt').open('w')as log:
 result=subprocess.run(cmd,cwd=folder,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=900)
text=(folder/'native.txt').read_text();errors=[line for line in text.splitlines()if re.search(r'\bERROR\b|panicked at|Shader compilation error',line)]
report_path=folder/'screenshots/native-acceptance.json';report=json.loads(report_path.read_text())if report_path.exists()else{}
for source in [folder/'native.txt',report_path]:
 if source.exists():(out/(a.case+'-'+source.name)).write_bytes(source.read_bytes())
receipt=dict(case=a.case,command=cmd,binary_sha256=a.sha256,git_head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),captured_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),returncode=result.returncode,wall_seconds=time.monotonic()-start,runtime_errors=errors,passed=result.returncode==0 and not errors and report.get('passed')is True,raw_folder=str(folder.relative_to(root)),raw_report_sha256=digest(report_path)if report_path.exists()else None,quality='high production default',overrides={k:v for k,v in env.items()if k.startswith('ROADDASH_')},limits='Opt-in synthetic initial placement; production rider motion thereafter. Not an exact missing historical replay, normal race, human acceptance or broad GPU/frame benchmark.')
(out/(a.case+'-receipt.json')).write_text(json.dumps(receipt,indent=2)+'\n');assert digest(binary)==a.sha256
print(json.dumps(receipt,indent=2));print(json.dumps({k:v for k,v in report.items()if k!='samples'},indent=2))
raise SystemExit(0 if receipt['passed']else 1)
