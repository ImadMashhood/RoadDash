"""Hash an already built private profile; never builds or launches it."""
import argparse,hashlib,json,os,subprocess
from pathlib import Path
from run_pair import tracked_paths

def digest(p):
    h=hashlib.sha256()
    with p.open('rb')as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
    return h.hexdigest()
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--root',type=Path,required=True);p.add_argument('--binary',type=Path,required=True);p.add_argument('--base-ref',required=True);p.add_argument('--repo-root',type=Path,required=True);p.add_argument('--toolchain',default='1.97.1');p.add_argument('--target-cpu',required=True);p.add_argument('--shared-qualification-sha256',required=True);p.add_argument('--qualification-report',type=Path);p.add_argument('--out',type=Path,required=True);a=p.parse_args();root=a.root.resolve();paths=[]
    for prefix in ['src','crates','content','art','assets','vendor']:
        for folder,_,names in os.walk(root/prefix,followlinks=True):
            paths.extend(Path(folder)/name for name in names)
            if len(paths)>100000:raise ValueError('profile inventory cap100000')
    for name in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:
        if(root/name).exists():paths.append(root/name)
    files={str(f.relative_to(root)):digest(f)for f in sorted(set(paths))}
    expected=tracked_paths(a.repo_root,a.base_ref)
    if not set(expected).issubset(files):raise ValueError('seal lacks complete historical tracked tree')
    source=hashlib.sha256(json.dumps(files,sort_keys=True,separators=(',',':')).encode()).hexdigest();binary=digest(a.binary)
    qualification=json.loads(a.qualification_report.read_text())if a.qualification_report else {}
    compiler=subprocess.check_output(['rustup','run',a.toolchain,'rustc','--version'],text=True).strip()
    qualified=(qualification.get('rustc_version')==compiler and qualification.get('target_cpu')==a.target_cpu and qualification.get('build_profile')=='release' and qualification.get('checks_passed')is True and qualification.get('source_manifest_sha256')==source and qualification.get('binary_sha256')==binary)
    result={'root':str(root),'metadata_repository':str(a.repo_root.resolve()),'historical_tracked_file_count':len(expected),'qualification_scope':qualification.get('checks_scope','No CPU scope supplied; native/performance pending'),'binary':str(a.binary.resolve()),'binary_sha256':binary,'base_ref':a.base_ref,'source_manifest_sha256':source,'source_files_sha256':files,'profile_qualified':qualified,'qualification_report':str(a.qualification_report)if a.qualification_report else None,'rustc_version':compiler,'build_profile':'release','target_cpu':a.target_cpu,'shared_qualification_sha256':a.shared_qualification_sha256,'note':'hashing reads/warms OS file cache; not a cold-boot preparation; compiler/build flags must also match actual original build receipt'}
    with a.out.open('x')as f:json.dump(result,f,indent=2);f.write('\n')
    print(json.dumps({'source_manifest_sha256':source,'binary_sha256':binary,'profile_qualified':qualified,'file_count':len(files)}))
