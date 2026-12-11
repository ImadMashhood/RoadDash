"""Independent OPTIONAL hash-pinned native-integer oracle. Never a live-game adapter.
No retail bytes/tables/disassembly are exported by this source. --execute is explicit.
"""
from pathlib import Path
import argparse,collections,hashlib,json,os,re,struct,subprocess,sys,time,datetime
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash')
EXE_HASH='73d7f9744b5b1a9482b3909950cdf3fe34119fe13d023b031e9c6739a60f18a2'
SPEC_HASH='8a1fca1e55929ad4bbb59efc4938e5acfc0757440f68995302313cf7531e25e7'
ACTOR=0x1001000; STACK=0x1010000; STOP=0x460000; BASE=0x400000
RANGES={'dispatch':(0x40acd0,0x40ad08),'throttle':(0x40adb0,0x40ae9f),'brake':(0x40aea0,0x40af43),'caller':(0x43489b,0x4348ed),'helper':(0x40b170,0x40b19a)}
CALLS={0x40ae96:0x40aea0,0x4348bd:0x40acd0,0x4348c6:0x40b170,0x4348e8:0x40acd0}
RETS={0x40ae66,0x40ae7b,0x40ae8f,0x40ae9e,0x40af2f,0x40af42,0x40b199}
OFFSETS={'step':0x18,'flags':0xc0,'speed':0xec,'output':0x114,'gear':0x23c,'memory':0x240,'inhibit':0x244,'drive_target':0x260,'drive_rise':0x264,'drive_return':0x268,'brake_target':0x27c,'brake_rise':0x280,'brake_return':0x284}
DEFAULTS={'step':1,'flags':0,'speed':1,'output':0,'gear':0,'memory':95,'inhibit':0,'drive_target':100,'drive_rise':10,'drive_return':7,'brake_target':-80,'brake_rise':-4,'brake_return':-8,'coefficient':65536,'counter':0,'special_mode':0}
SYNTHETIC=[
 {'name':'throttle_clamp','kind':'dispatch','inputs':[1],'set':{},'expected':[100,100]},
 {'name':'positive_release','kind':'dispatch','inputs':[0],'set':{},'expected':[88,88]},
 {'name':'ordered_both_real_caller','kind':'caller','inputs':[3],'set':{},'expected':[96,0]},
 {'name':'reversed_order_comparison_not_player_caller','kind':'dispatch','inputs':[2,1],'set':{},'expected':[100,100]},
 {'name':'zero_speed_brake','kind':'dispatch','inputs':[2],'set':{'speed':0},'expected':[0,0]},
 {'name':'output_inhibit_keeps_memory','kind':'dispatch','inputs':[1],'set':{'inhibit':1},'expected':[100,0]},
 {'name':'reverse_negate_before_sar','kind':'dispatch','inputs':[2],'set':{'memory':100,'speed':-1},'expected':[96,-1]},
 {'name':'negative_release_far_literal_branch','kind':'dispatch','inputs':[0],'set':{'memory':-40},'expected':[0,0]},
 {'name':'negative_release_near_literal_branch','kind':'dispatch','inputs':[0],'set':{'memory':-4},'expected':[4,0]},
 {'name':'low32_rise_overflow','kind':'dispatch','inputs':[1],'set':{'memory':0,'step':2,'drive_rise':0x40000000},'expected':[-2147483648,-8388608]},
 {'name':'low32_gear_product','kind':'dispatch','inputs':[1],'set':{'coefficient':0x40000000},'expected':[100,0]},
 {'name':'intmin_negation_wrap','kind':'dispatch','inputs':[2],'set':{'memory':-2147483648,'brake_target':-2147483648,'speed':-1},'expected':[-2147483648,-8388608]},
 {'name':'selected_player_counter_fallback','kind':'dispatch','inputs':[1],'set':{'counter':1},'expected':[91,0]},
 {'name':'flag10_fallback','kind':'dispatch','inputs':[1],'set':{'flags':0x10},'expected':[91,0]},
 {'name':'zero_native_multiplier','kind':'dispatch','inputs':[1],'set':{'step':0},'expected':[95,95]},
]
class GuardError(RuntimeError):pass
def sha(b):return hashlib.sha256(b).hexdigest()
def signed(v):return struct.unpack('<i',struct.pack('<I',v&0xffffffff))[0]
def word(v):return struct.pack('<I',v&0xffffffff)
def hashes(exe,spec):
 if sha(exe)!=EXE_HASH or sha(spec)!=SPEC_HASH:raise GuardError('unsupported reference hashes BEFORE PE/resource mapping')
def parameters(fields,kind,value):
 if fields['flags']&~0x10:raise GuardError('unsupported actor flag incl0x20')
 if fields['special_mode']!=0:raise GuardError('unsupported special-mode branch')
 if not 0<=fields['gear']<=5:raise GuardError('unsupported bounded selector')
 if fields['step']not in [0,1,2]:raise GuardError('unsupported native multiplier')
 if kind=='dispatch'and value not in [0,1,2]:raise GuardError('dispatcher mode is NOT bitmask3')
 if kind=='caller'and value not in [0,1,2,3]:raise GuardError('unsupported caller input bits')
def valid_access(address,size,write,gear):
 fields={(ACTOR+v,1 if k in ['flags','inhibit']else 4)for k,v in OFFSETS.items()if k!='output'}
 fields.add((ACTOR+0x1d0+16*gear,4))
 globals={(0x4642d8,4),(0x4753c4,4),(0x4b7ed0,4),(0x476c98,1)}
 if STACK-32<=address and address+size<=STACK+4 and size==4 and address%4==0:return
 if write:
  if(address,size)in[(ACTOR+0x114,4),(ACTOR+0x240,4)]:return
 elif(address,size)in fields|globals:return
 raise GuardError(f'out-of-contract {"write"if write else"read"} {address:#x}/{size}')
def guarded_call(site,target):
 if CALLS.get(site)!=target:raise GuardError(f'unsupported call {site:#x}->{target:#x}')
def guard_controls(exe,spec):
 passed=[]
 def rejects(name,fn):
  try:fn()
  except GuardError:passed.append(name);return
  raise GuardError('negative guard accepted:'+name)
 rejects('wrong_exe_before_mapping',lambda:hashes(b'wrong',spec));rejects('wrong_spec_before_mapping',lambda:hashes(exe,b'wrong'))
 for name,changes,kind,value in [('mode3',{},'dispatch',3),('caller_bits4',{},'caller',4),('flag20',{'flags':0x20},'dispatch',1),('special_mode',{'special_mode':1},'dispatch',1),('selector6',{'gear':6},'dispatch',1),('negative_step',{'step':-1},'dispatch',1)]:rejects(name,lambda c=changes,k=kind,v=value:parameters(DEFAULTS|c,k,v))
 rejects('actor_unknown_write',lambda:valid_access(ACTOR+0x200,4,True,0));rejects('unknown_read',lambda:valid_access(0x400100,4,False,0));rejects('unknown_call',lambda:guarded_call(0x40ae96,0x405ea0));return passed
class Machine:
 def __init__(self,exe,instructions,api):
  self.u=api.Uc(api.UC_ARCH_X86,api.UC_MODE_32);self.api=api;self.instructions=instructions;self.total=collections.Counter();self.calls=collections.Counter();self.reads=collections.Counter();self.writes=collections.Counter();self.run=None;self.error=None
  u=self.u;u.mem_map(BASE,0x100000,api.UC_PROT_READ);pe=struct.unpack_from('<I',exe,0x3c)[0]
  if exe[:2]!=b'MZ'or exe[pe:pe+4]!=b'PE\0\0'or struct.unpack_from('<H',exe,pe+4)[0]!=0x14c or struct.unpack_from('<H',exe,pe+24)[0]!=0x10b or struct.unpack_from('<I',exe,pe+52)[0]!=BASE:raise GuardError('unsupported PE32/base')
  hdr=pe+24+struct.unpack_from('<H',exe,pe+20)[0];self.text=[]
  for n in range(struct.unpack_from('<H',exe,pe+6)[0]):
   h=hdr+n*40;vs,va,rs,off=struct.unpack_from('<4I',exe,h+8)
   if off+rs>len(exe)or va+max(vs,rs)>0x100000:raise GuardError('PE section outside fixed image')
   u.mem_write(BASE+va,exe[off:off+rs])
   if exe[h:h+8].rstrip(b'\0')==b'.text':
    if va%4096:raise GuardError('unaligned supported text')
    size=(max(vs,rs)+4095)//4096*4096;u.mem_protect(BASE+va,size,api.UC_PROT_READ|api.UC_PROT_EXEC);self.text.append((BASE+va,rs,sha(exe[off:off+rs])))
  u.mem_map(0x1000000,0x20000,api.UC_PROT_READ|api.UC_PROT_WRITE)
  u.hook_add(api.UC_HOOK_CODE,self.code);u.hook_add(api.UC_HOOK_MEM_READ|api.UC_HOOK_MEM_WRITE,self.memory)
 def abort(self,error):
  if self.error is None:self.error=str(error)
  self.u.emu_stop()
 def code(self,u,address,size,_):
  try:
   run=self.run;run['instructions']+=1;self.total[address]+=1
   if address not in self.instructions or run['instructions']>run['cap']:raise GuardError(f'unexpected instruction/budget {address:#x}')
   opcode=bytes(u.mem_read(address,1))[0]
   if opcode==0xe8:
    target=address+size+struct.unpack('<i',u.mem_read(address+1,4))[0];guarded_call(address,target);run['returns'].append(address+size);self.calls[(address,target)]+=1
    if target==0x40acd0:run['dispatch_modes'].append(signed(u.reg_read(self.api.x86_const.UC_X86_REG_EDX)))
   if opcode in[0xc3,0xc2]:
    if opcode!=0xc3 or address not in RETS or not run['returns']:raise GuardError('unexpected RET')
    sp=u.reg_read(self.api.x86_const.UC_X86_REG_ESP);actual=struct.unpack('<I',u.mem_read(sp,4))[0];want=run['returns'].pop()
    if actual!=want:raise GuardError(f'return address mismatch {actual:#x}!={want:#x}')
  except Exception as error:self.abort(error)
 def memory(self,u,access,address,size,value,_):
  try:
   write=access==self.api.UC_MEM_WRITE;valid_access(address,size,write,self.fields['gear']);(self.writes if write else self.reads)[(address,size)]+=1
  except Exception as error:self.abort(error)
 def setup(self,fields,raw_spec=None):
  self.fields=DEFAULTS|fields;u=self.u;u.mem_write(ACTOR,b'\xa5'*4096)
  if raw_spec is not None:
   if len(raw_spec)!=356:raise GuardError('SPEC schema89words')
   u.mem_write(ACTOR+0x1c4,raw_spec[7*4:83*4])
  for k,offset in OFFSETS.items():u.mem_write(ACTOR+offset,bytes([self.fields[k]])if k in['flags','inhibit']else word(self.fields[k]))
  if raw_spec is None:u.mem_write(ACTOR+0x1d0+16*self.fields['gear'],word(self.fields['coefficient']))
  u.mem_write(0x4642d8,word(ACTOR));u.mem_write(0x4753c4,word(self.fields['counter']));u.mem_write(0x476c98,bytes([self.fields['special_mode']]))
 def step(self,kind,value):
  parameters(self.fields,kind,value);u=self.u;x=self.api.x86_const;registers={x.UC_X86_REG_EBX:0x1b1b1b1b,x.UC_X86_REG_ESI:0x2c2c2c2c,x.UC_X86_REG_EDI:ACTOR if kind=='caller'else 0x3d3d3d3d,x.UC_X86_REG_EBP:0x4e4e4e4e}
  for reg,v in registers.items():u.reg_write(reg,v)
  u.reg_write(x.UC_X86_REG_ESP,STACK);u.reg_write(x.UC_X86_REG_ECX,ACTOR);u.reg_write(x.UC_X86_REG_EDX,value);u.mem_write(STACK-32,b'\x5a'*36)
  if kind=='caller':u.mem_write(0x4b7ed0,word(value));begin,end,returns,cap=0x43489b,0x4348ed,[],512
  else:u.mem_write(STACK,word(STOP));begin,end,returns,cap=0x40acd0,STOP,[STOP],256
  before=bytearray(u.mem_read(ACTOR,4096));self.run={'instructions':0,'cap':cap,'returns':returns,'dispatch_modes':[]};self.error=None
  u.emu_start(begin,end,count=cap)
  if self.error:raise GuardError(self.error)
  if u.reg_read(x.UC_X86_REG_EIP)!=end or self.run['returns']:raise GuardError('instruction cap/endpoint/callstack incomplete')
  expected_sp=STACK if kind=='caller'else STACK+4
  if u.reg_read(x.UC_X86_REG_ESP)!=expected_sp:raise GuardError('unbalanced stack')
  for reg,v in registers.items():
   if u.reg_read(reg)!=v:raise GuardError('callee-preserved register changed')
  if u.reg_read(x.UC_X86_REG_ECX)!=ACTOR:raise GuardError('object pointer changed')
  after=bytearray(u.mem_read(ACTOR,4096))
  for offset in [0x114,0x240]:before[offset:offset+4]=after[offset:offset+4]
  if before!=after:raise GuardError('actor canary mutation')
  modes={0:[0],1:[1],2:[2],3:[1,2]}[value]if kind=='caller'else[value]
  observed=self.run['dispatch_modes']if kind=='caller'else[value]
  if observed!=modes:raise GuardError('normal caller mode order differs')
  return {'memory':signed(struct.unpack('<I',u.mem_read(ACTOR+0x240,4))[0]),'output':signed(struct.unpack('<I',u.mem_read(ACTOR+0x114,4))[0]),'instructions':self.run['instructions'],'actual_caller_modes':observed}
 def immutable(self):
  for start,size,want in self.text:
   if sha(bytes(self.u.mem_read(start,size)))!=want:raise GuardError('native code mutated')
def instruction_boundaries(exe_path):
 found=set()
 for start,end in RANGES.values():
  text=subprocess.check_output(['objdump','-d','-Mintel','--no-show-raw-insn',f'--start-address={start}',f'--stop-address={end}',str(exe_path)],text=True,env=os.environ|{'LC_ALL':'C'})
  for line in text.splitlines():
   m=re.match(r'\s*([0-9a-f]+):\s+(.*)',line)
   if m and not m.group(2).startswith('int3'):found.add(int(m.group(1),16))
 return found

def main():
 p=argparse.ArgumentParser();p.add_argument('--exe',type=Path,required=True);p.add_argument('--spec',type=Path,required=True);p.add_argument('--derived',type=Path,required=True);p.add_argument('--plan',type=Path,required=True);p.add_argument('--out',type=Path,required=True);p.add_argument('--execute',action='store_true');a=p.parse_args();a.out.mkdir(exist_ok=False,parents=True);summary={'status':'preparing','retail_code_executed':False,'completed_synthetic':[],'completed_cases':0,'native_trace_ticks':0,'machine_calls':0,'source_sha256':sha(Path(__file__).read_bytes()),'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()};machine=None
 try:
  exe=a.exe.read_bytes();spec=a.spec.read_bytes();hashes(exe,spec);plan=json.loads(a.plan.read_text());derived=json.loads(a.derived.read_text())
  if sha(a.derived.read_bytes())!=plan['derived_sha256']or SYNTHETIC!=plan['synthetic_controls']or plan['input_bits_64']!=[1]*16+[0]*16+[2]*16+[3]*16:raise GuardError('declared synthetic/input plan changed')
  if sha(Path(__file__).read_bytes())!=plan['oracle_source_sha256'] or sha((ROOT/'tools/read_animation_context.py').read_bytes())!=plan['resource_reader_sha256']:raise GuardError('declared source/reader changed')
  matrix={(i,r)for i in range(1,16)for r in[50,75,145,200]}
  if len(derived['cases'])!=60 or {(c['spec_id'],c['rider_value'])for c in derived['cases']}!=matrix:raise GuardError('not exact declared60case matrix')
  summary['pure_guard_controls']=guard_controls(exe,spec);import unicorn
  import unicorn.x86_const
  if unicorn.__version__!='2.1.4':raise GuardError('require pinnedUnicorn2.1.4')
  summary['unicorn_version']=unicorn.__version__;summary['exe_sha256']=sha(exe);summary['spec_sha256']=sha(spec);summary['plan_sha256']=sha(a.plan.read_bytes());summary['declared_case_count']=60;summary['declared_trace_ticks']=3840
  if not a.execute:summary['status']='prepared_no_retail_execution';return 0
  sys.path.insert(0,str(ROOT/'tools'));from read_animation_context import resources
  records=resources(spec);instructions=instruction_boundaries(a.exe);machine=Machine(exe,instructions,unicorn)
  with(a.out/'private-derived-traces.jsonl').open('w')as traces:
   for control in SYNTHETIC:
    summary['current_case']=control['name'];machine.setup(control['set']);steps=[]
    for value in control['inputs']:steps.append(machine.step(control['kind'],value));summary['machine_calls']+=1
    observed=[steps[-1]['memory'],steps[-1]['output']];traces.write(json.dumps({'synthetic':control['name'],'steps':steps})+'\n');traces.flush()
    if observed!=control['expected']:raise GuardError(f'synthetic mismatch {control["name"]}: {observed}!={control["expected"]}')
    machine.immutable();summary['completed_synthetic'].append(control['name'])
   for c in sorted(derived['cases'],key=lambda c:(c['spec_id'],c['rider_value'])):
    summary['current_case']={'spec_id':c['spec_id'],'rider_value':c['rider_value']};cal=c['calibration'];fields={k:cal[k]for k in['drive_target','drive_rise','drive_return','brake_target','brake_rise','brake_return']}|{'memory':0,'output':0,'gear':0,'step':1,'speed':1,'flags':0,'inhibit':0};machine.setup(fields,records['SPEC',c['spec_id']])
    for tick,bits in enumerate(plan['input_bits_64']):
     v=machine.step('caller',bits);summary['machine_calls']+=1;summary['native_trace_ticks']+=1;traces.write(json.dumps({'spec_id':c['spec_id'],'rider_value':c['rider_value'],'tick':tick,'bits':bits,'observed':v})+'\n')
    traces.flush();machine.immutable();summary['completed_cases']+=1
  summary['status']='passed_bounded_native_observations_no_Rust_rule';return 0
 except Exception as error:summary['status']='FAILED_STOPPED_FIRST_ERROR';summary['first_error']=type(error).__name__+': '+str(error);return 1
 finally:
  if machine is not None:summary['retail_code_executed']=bool(machine.total);summary['actual_executed_instruction_count']=sum(machine.total.values());summary['visited_instruction_addresses']=[hex(x)for x in sorted(machine.total)];summary['actual_call_counts']={f'{a:#x}->{b:#x}':n for(a,b),n in machine.calls.items()};summary['actual_data_read_cells']=[{'address':hex(a),'size':b,'count':n}for(a,b),n in sorted(machine.reads.items())];summary['actual_data_write_cells']=[{'address':hex(a),'size':b,'count':n}for(a,b),n in sorted(machine.writes.items())]
  summary['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();(a.out/'aggregate.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps({k:summary[k]for k in ['status','completed_cases','native_trace_ticks','completed_synthetic']},indent=2),flush=True)
if __name__=='__main__':sys.exit(main())
