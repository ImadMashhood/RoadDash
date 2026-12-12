"""Private dry-only gear/speed oracle preparation. Never executes retail code."""
from pathlib import Path
import hashlib, importlib.util, itertools, json, struct, sys
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash')
HERE=Path(__file__).resolve().parent
DRIVE=ROOT/'output/testing/epic01-reference-drive-brake-abi-private/drive_oracle.py'
READER=ROOT/'tools/read_animation_context.py'
EXE=Path('/home/imad/.local/share/roaddash-reference/1997-disc/extracted/ROADRASH/ROADRASH.EXE')
SPEC=EXE.parent/'DATA/BIKESPEC.RSC'
SHA=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
PIN_DRIVE='e63d6dcd769481068e5bffdcb706286fe564c68fd96380b17a7fbf10f1897347'
PIN_READER='7746b6e16b73bd7c096a8e7403a4679a712282f1246a60df6c0144bd8e4a3be0'
ACTOR=0x1001000;STACK=0x1010000
class GuardError(ValueError):pass
def require(ok,why):
 if not ok:raise GuardError(why)
def signed(v):return struct.unpack('<i',struct.pack('<I',v&0xffffffff))[0]
def validate_case(case):
 kind=case['kind'];fields=case['fields']
 if kind=='gear':require(-1<=fields['gear']<=7,'unsupported input selector')
 elif kind=='coefficient':
  require(0<=fields['gear']<=6,'unsupported coefficient selector')
  require(fields['flags']==fields['inhibit']==fields['counter']==fields['special_mode']==0,'coefficient excluded branch')
  require(fields['memory']==fields['drive_target'] and fields['memory']>0,'coefficient-only state premise')
 elif kind=='speed':
  require(fields['contact']==0,'contact!=0 rejected BEFORE execution')
  require(fields['step']in[0,1,2],'unsupported native multiplier')
 else:raise GuardError('unknown case kind')
 for value in fields.values():require(type(value)is int and -2**31<=value<2**31,'not signed i32')

def valid_access(kind,address,size,write,current_selector,table_read=False):
 if kind=='coefficient' and not write and size==1 and address in[ACTOR+0xc0,ACTOR+0x244]:return
 require(size==4 and address%4==0,'not aligned dword access')
 lower={'gear':-8,'speed':-12,'coefficient':-12}[kind]
 if STACK+lower<=address and address+size<=STACK+4:return
 reads={'gear':{0x23c,0xec},'speed':{0x18,0xec,0x114,0x118,0x150,0x160},'coefficient':{0x18,0x23c,0x240,0x260,0x264,0x268}}[kind]
 writes={'gear':{0x23c},'speed':{0xec,0x15c},'coefficient':{0x114,0x240}}[kind]
 # Byte fields below are deliberately handled separately by the actual runner;
 # no mapped actor range or entire table range is an access permission.
 if table_read:
  require(not write and kind in['gear','coefficient'],'not a table read')
  require(0<=current_selector<=6,'actual selector must be clamped BEFORE table read')
  selected={0x1d4+16*current_selector,0x1d8+16*current_selector}if kind=='gear'else{0x1d0+16*current_selector}
  require(address-ACTOR in selected,'not the current selected table cell');return
 if address-ACTOR in(writes if write else reads):return
 if kind=='speed'and write and address==0x4c3cec:return
 if kind=='coefficient'and not write and address in[0x4642d8,0x4753c4]:return
 raise GuardError('out-of-contract memory access')

OVERFLOW=[
 {'name':'intmin_speed','fields':{'speed':-2147483648,'step':1,'output':0,'drag_coefficient':256,'lateral':0,'contact':0}},
 {'name':'intmax_speed','fields':{'speed':2147483647,'step':1,'output':0,'drag_coefficient':256,'lateral':0,'contact':0}},
 {'name':'drag_product_wrap','fields':{'speed':2147483647,'step':1,'output':0,'drag_coefficient':2147483647,'lateral':0,'contact':0}},
 {'name':'intmin_lateral','fields':{'speed':1024,'step':1,'output':0,'drag_coefficient':0,'lateral':-2147483648,'contact':0}},
 {'name':'drive_step_wrap','fields':{'speed':1,'step':2,'output':1073741824,'drag_coefficient':0,'lateral':0,'contact':0}},
 {'name':'reverse_intmin_drive','fields':{'speed':-1,'step':1,'output':-2147483648,'drag_coefficient':0,'lateral':0,'contact':0}},
 {'name':'positive_cross_zero','fields':{'speed':1,'step':1,'output':-2,'drag_coefficient':0,'lateral':0,'contact':0}},
 {'name':'reverse_cross_zero','fields':{'speed':-1,'step':1,'output':2,'drag_coefficient':0,'lateral':0,'contact':0}},
]

def main():
 require(len(sys.argv)==1,'dry-only preparation accepts NO execute option')
 require(SHA(DRIVE)==PIN_DRIVE and SHA(READER)==PIN_READER,'framework/reader changed')
 api=importlib.util.spec_from_file_location('verified_drive_framework',DRIVE);drive=importlib.util.module_from_spec(api);api.loader.exec_module(drive)
 drive.hashes(EXE.read_bytes(),SPEC.read_bytes())
 reader_spec=importlib.util.spec_from_file_location('verified_reader',READER);reader=importlib.util.module_from_spec(reader_spec);reader_spec.loader.exec_module(reader)
 records=reader.resources(SPEC.read_bytes());ids=sorted(k[1]for k in records if k[0]=='SPEC');require(ids==list(range(1,16)),'exact15SPEC records')
 cases=[]
 for spec_id in ids:
  words=struct.unpack('<89i',records['SPEC',spec_id])
  for gear in range(7):
   for edge in['upper','lower']:
    threshold=words[(11 if edge=='upper'else 12)+4*gear]
    for neighbor in[-1,0,1]:
     # Table-dependent native speed values are retained only in PRIVATE plan.
     cases.append({'id':f'gear/spec{spec_id}/g{gear}/{edge}/{neighbor:+d}','kind':'gear','spec_id':spec_id,'fields':{'gear':gear,'speed':signed(threshold+neighbor)}})
 for gear,speedname,speed in itertools.product([-1,7],['hold','up','down'],[0]):
  actual_speed={'hold':75,'up':101,'down':49}[speedname]
  cases.append({'id':f'gear/synthetic/{gear}/{speedname}','kind':'gear','synthetic_thresholds':{'upper':100,'lower':50},'fields':{'gear':gear,'speed':actual_speed}})
 for spec_id,gear,memory in itertools.product(ids,range(7),[1,100]):
  cases.append({'id':f'coefficient/spec{spec_id}/g{gear}/m{memory}','kind':'coefficient','spec_id':spec_id,'fields':{'gear':gear,'memory':memory,'drive_target':memory,'flags':0,'inhibit':0,'counter':0,'special_mode':0,'drive_rise':10,'drive_return':7}})
 for speed,step,output,drag,lateral in itertools.product([-1024,-1,0,1,1024],[0,1,2],[-256,0,256],[0,256],[0,16]):
  cases.append({'id':f'speed/{speed}/{step}/{output}/{drag}/{lateral}','kind':'speed','fields':{'speed':speed,'step':step,'output':output,'drag_coefficient':drag,'lateral':lateral,'contact':0}})
 cases += [{'id':'overflow/'+c['name'],'kind':'speed','fields':c['fields']}for c in OVERFLOW]
 require(len(cases)==1034 and len({c['id']for c in cases})==1034,'whole-case set coverage')
 for c in cases:validate_case(c)
 checks=[]
 def reject(name,fn):
  try:fn()
  except (GuardError,drive.GuardError):checks.append(name);return
  raise GuardError('guard unexpectedly accepted:'+name)
 reject('contact1',lambda:validate_case({'kind':'speed','fields':OVERFLOW[0]['fields']|{'contact':1}}))
 reject('contact_negative',lambda:validate_case({'kind':'speed','fields':OVERFLOW[0]['fields']|{'contact':-1}}))
 reject('unknown_kind',lambda:validate_case({'kind':'terrain','fields':{}}))
 reject('selector_before_clamp',lambda:valid_access('gear',ACTOR+0x1d4,4,False,7,True))
 reject('other_selector_field',lambda:valid_access('gear',ACTOR+0x1d4+16,4,False,0,True))
 reject('coefficient_slot7',lambda:valid_access('coefficient',ACTOR+0x1d0+16*7,4,False,7,True))
 reject('unknown_actor_read',lambda:valid_access('speed',ACTOR+0x154,4,False,0))
 reject('unknown_actor_write',lambda:valid_access('gear',ACTOR+0xec,4,True,0))
 reject('below_stack',lambda:valid_access('gear',STACK-12,4,False,0))
 reject('wide_byte_field',lambda:valid_access('coefficient',ACTOR+0xc0,4,False,0))
 reject('unexpected_byte_write',lambda:valid_access('coefficient',ACTOR+0x244,1,True,0))
 valid_access('coefficient',ACTOR+0xc0,1,False,0)
 valid_access('coefficient',ACTOR+0x244,1,False,0)
 reject('unaligned',lambda:valid_access('gear',STACK-1,4,False,0))
 reject('bad_exe_hash',lambda:drive.hashes(b'unsupported',SPEC.read_bytes()))
 reject('bad_spec_hash',lambda:drive.hashes(EXE.read_bytes(),b'unsupported'))
 valid_access('gear',ACTOR+0x23c,4,False,-1)
 valid_access('gear',ACTOR+0x23c,4,False,7)
 valid_access('gear',ACTOR+0x23c,4,True,-1)
 for kind,offset in [('gear',0x1d4),('coefficient',0x1d0)]:
  valid_access(kind,ACTOR+offset+16*6,4,False,6,True)
 plan={'schema':1,'scope':'DRY preparation only; no emulator runner implemented or executed','exe_sha256':SHA(EXE),'spec_sha256':SHA(SPEC),'source_sha256':SHA(Path(__file__)),'drive_framework_sha256':PIN_DRIVE,'reader_sha256':PIN_READER,'whole_case_count':len(cases),'counts':{'gear_table':630,'gear_synthetic':6,'coefficient':210,'speed_contact0':180,'speed_overflow':8},'overflow_controls':OVERFLOW,'cases':cases}
 (HERE/'DECLARED_PRIVATE_CASESET.json').write_text(json.dumps(plan,indent=2)+'\n')
 summary={k:v for k,v in plan.items()if k!='cases'};summary['private_caseset_sha256']=SHA(HERE/'DECLARED_PRIVATE_CASESET.json');summary['guards_passed']=checks;summary['guards_count']=len(checks);summary['retail_executions']=0
 (HERE/'DRY_RESULT.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps({k:summary[k]for k in['whole_case_count','counts','guards_count','retail_executions','private_caseset_sha256']},indent=2))
if __name__=='__main__':main()
