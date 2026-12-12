"""Full runtime package audit; reads actual path selectors and every Root media byte."""
from pathlib import Path
import hashlib,json,struct,os,datetime,collections,urllib.parse
BASE=Path(__file__).resolve().parent
ROOT=BASE.parents[2]
SOURCE=BASE/'source08-supported-candidate'
BINARY=BASE/'source08-supported-built-road-dash'
CWD=SOURCE/'output/testing/epic01-private08-supported-city02-city-recovery-default'
def digest(p):
 h=hashlib.sha256()
 with p.open('rb')as f:
  for block in iter(lambda:f.read(1024*1024),b''):h.update(block)
 return h.hexdigest()
def choose():
 exe=BINARY.resolve();beside=exe.parent
 default=[beside/'assets',SOURCE/'assets',CWD/'assets']
 props=[beside/'assets/props',SOURCE/'art/props/mesh_assets']
 arch=[beside/'assets/architecture',SOURCE/'art/buildings/mesh_assets']
 return {'default':{'source_id':'default','candidates':[{'path':str(p),'is_dir':p.is_dir(),'is_symlink':p.is_symlink(),'resolved':str(p.resolve())}for p in default],'selected':str(next(p for p in default if p.is_dir()))},'props':{'source_id':'props','candidates':[{'path':str(p),'is_dir':p.is_dir(),'is_symlink':p.is_symlink(),'resolved':str(p.resolve())}for p in props],'selected':str(next(p for p in props if p.is_dir()))},'architecture':{'source_id':'architecture','candidates':[{'path':str(p),'is_dir':p.is_dir(),'is_symlink':p.is_symlink(),'resolved':str(p.resolve())}for p in arch],'selected':str(next(p for p in arch if p.is_dir()))},'race_music':{'source_id':'direct manifest read','selected':str(SOURCE/'local-media/Asphalt_Blur_Instrumental_RoFormer.wav'),'exists':(SOURCE/'local-media/Asphalt_Blur_Instrumental_RoFormer.wav').is_file()}}
def glb(p):
 raw=p.read_bytes();assert raw[:4]==b'glTF'and len(raw)>=20,p
 magic,version,length=struct.unpack_from('<III',raw);assert version==2 and length==len(raw),p
 n,t=struct.unpack_from('<II',raw,12);assert t==0x4e4f534a,p
 data=json.loads(raw[20:20+n]);refs=[]
 for obj in [*data.get('buffers',[]),*data.get('images',[])]:
  uri=obj.get('uri')
  if uri and not uri.startswith('data:'):
   q=(p.parent/urllib.parse.unquote(uri)).resolve();assert q.is_file(),(p,uri);refs.append(str(q))
 return refs

def main():
 stamp=datetime.datetime.now(datetime.timezone.utc).isoformat();paths=choose();assert paths['default']['selected']==str(SOURCE/'assets');assert paths['props']['selected']==str(SOURCE/'art/props/mesh_assets');assert paths['architecture']['selected']==str(SOURCE/'art/buildings/mesh_assets')
 assert str(SOURCE).encode() in BINARY.read_bytes(),'compiled manifest literal missing'
 before=json.loads((BASE/'SOURCE08_AUXILIARY_INPUTS.json').read_text())['required_inputs']
 for name,h in before.items():assert digest(SOURCE/name)==h,name
 inventories={};hashes={};rows=[]
 for folder in ['assets','art','local-media']:
  originals=sorted(p for p in(ROOT/folder).rglob('*')if p.is_file());copied=sorted(p.relative_to(SOURCE/folder)for p in(SOURCE/folder).rglob('*')if p.is_file());assert [p.relative_to(ROOT/folder)for p in originals]==copied,folder+' incomplete/extra file inventory'
  size=0
  for i,p in enumerate(originals):
   name=str(p.relative_to(ROOT));q=SOURCE/name;a=p.stat();c=q.stat();h=digest(p);assert h==digest(q),name
   assert a.st_size==c.st_size;size+=a.st_size;hashes[name]=h
   rows.append({'path':name,'bytes':a.st_size,'source_mtime_ns':a.st_mtime_ns,'package_mtime_ns':c.st_mtime_ns,'source_mode':a.st_mode,'package_mode':c.st_mode,'source_symlink':p.is_symlink(),'package_symlink':q.is_symlink(),'source_resolved':str(p.resolve()),'package_resolved':str(q.resolve()),'independent_source_package_inode':(a.st_dev,a.st_ino)!=(c.st_dev,c.st_ino),'sha256':h})
   if i%500==0:print('RUNTIME_AUDIT',folder,i,len(originals),flush=True)
  inventories[folder]={'files':len(originals),'logical_bytes':size};print('RUNTIME_AUDIT_DONE',folder,len(originals),size,flush=True)
 props=json.loads((SOURCE/'content/props.json').read_text());assert len(props['records'])==369;assert len({p['id']for p in props['records']})==369
 propfiles=set();refs=set()
 for p in props['records']:
  assert len(p['files'])==3
  for name in [*p['files'],*p.get('skin_files',[])]:
   file=Path(paths['props']['selected'])/name;assert file.is_file(),(p['id'],name);propfiles.add(str(file.relative_to(SOURCE)));refs.update(glb(file))
 designs=json.loads((SOURCE/'art/buildings/mesh_assets/catalog_designs.json').read_text())['designs'];archfiles=set()
 for d in designs:
  for lod in range(3):
   for sub in ['models','front_modules','storey_kit']:
    p=Path(paths['architecture']['selected'])/sub/f"{d['id']}_lod{lod}.glb"
    if p.is_file():archfiles.add(str(p.relative_to(SOURCE)));refs.update(glb(p))
  assert (Path(paths['architecture']['selected'])/'models'/f"{d['id']}_lod2.glb").is_file(),d['id']
 # All selected runtime GLBs, not only the first visible catalog slots.
 all_glbs=set(SOURCE/'assets'/p.relative_to(SOURCE/'assets')for p in(SOURCE/'assets').rglob('*.glb'))
 for key in ['props','architecture']:all_glbs.update(Path(paths[key]['selected']).rglob('*.glb'))
 for p in all_glbs:refs.update(glb(p))
 code={name:digest(SOURCE/name)for name in ['src/models.rs','src/props.rs','src/world_gen/city/mod.rs','src/sound/race_music.rs','src/animation.rs']}
 for name,h in code.items():assert digest(ROOT/name)==h,name
 result={'status':'PASS_FULL_RUNTIME_PACKAGE_PREFLIGHT_NOT_NATIVE','created_utc':stamp,'binary':str(BINARY),'binary_sha256':digest(BINARY),'compiled_manifest':str(SOURCE),'compiled_manifest_literal_present_in_elf':True,'planned_native_cwd':str(CWD),'actual_path_selections':paths,'selector_primary_source_hashes':code,'original_compiled_auxiliary224_unchanged':True,'inventory':inventories,'files':hashes,'file_stat_records':rows,'runtime_files_sha256':hashlib.sha256(json.dumps(hashes,sort_keys=True).encode()).hexdigest(),'props_catalog_records':369,'unique_props_ids':369,'all_catalog_prop_lod_skin_files_valid':len(propfiles),'building_catalog_designs':len(designs),'building_lod_files_valid':len(archfiles),'all_selected_runtime_glbs_valid':len(all_glbs),'all_external_glb_media_references_exist':len(refs),'animation_runtime':'src/animation.rs embedded assets/models/motion.json; actual full art/animation and full assets copied/fenced; no rig or animation tuning','scope':'Complete Root assets/art/local-media stat+byte equivalence, actual executable-sibling precedence and compiled fallback; no NativeCity/default/physics/performance or legal-clearance claim'}
 (BASE/'SOURCE08_RUNTIME_PACKAGE_FULL.json').write_text(json.dumps(result,indent=2)+'\n');print('RUNTIME_PACKAGE_PASS',result['runtime_files_sha256'],inventories,len(propfiles),len(all_glbs),flush=True)
if __name__=='__main__':main()
