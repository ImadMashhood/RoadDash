"""Exact reviewed V2 owned-process helper slice; source pin adjacent."""
import json,os,signal,subprocess,time
from pathlib import Path

class RunnerInterrupted(Exception):
 def __init__(self,signum):self.signum=signum;super().__init__(f'runner observed {signal.Signals(signum).name}')

def atomic_json(path,value):
 path.parent.mkdir(parents=True,exist_ok=True);temporary=path.with_name(path.name+'.tmp');temporary.write_text(json.dumps(value,indent=2)+'\n');os.replace(temporary,path)

def start_tick(pid):
 try:return int(Path(f'/proc/{pid}/stat').read_text().rpartition(')')[2].split()[19])
 except (OSError,ValueError,IndexError):return None

def live_group_members(pgid):
 members=[]
 for proc in Path('/proc').iterdir():
  if not proc.name.isdigit():continue
  try:
   fields=(proc/'stat').read_text().rpartition(')')[2].split()
   if int(fields[2])==pgid and fields[0]!='Z':members.append({'pid':int(proc.name),'session':int(fields[3]),'start_tick':int(fields[19])})
  except (OSError,ValueError,IndexError):continue
 return members

def group_owned(child,identity):
 if identity is None:return False
 members=live_group_members(child.pid)
 leader=next((m for m in members if m['pid']==child.pid),None)
 # A reused PID/session is not our child; an absent leader cannot prove surviving members.
 return leader is not None and leader['start_tick']==identity and all(m['session']==child.pid and m['start_tick']>=identity for m in members)

def signal_group(pgid,signum):os.killpg(pgid,signum)

def cleanup_owned(child,identity,reason):
 actions=[]
 # Never signal a mere matching process name/PID; require the recorded new-session identity.
 if not live_group_members(child.pid):
  child.poll();return {'reason':reason,'actions':actions,'native_exit_code':child.returncode,'live_owned_group_after':False}
 if not group_owned(child,identity):return {'reason':reason,'actions':actions,'ownership_refused':True,'native_exit_code':child.poll(),'live_owned_group_after':True}
 for signum,deadline in [(signal.SIGTERM,20.),(signal.SIGKILL,10.)]:
  if not live_group_members(child.pid):break
  if not group_owned(child,identity):actions.append({'action':'ownership_lost_no_signal'});break
  try:signal_group(child.pid,signum);actions.append({'action':'signal','signal':signal.Signals(signum).name,'owned_PGID':child.pid,'time_unix':time.time()})
  except ProcessLookupError:break
  until=time.monotonic()+deadline
  while time.monotonic()<until:
   child.poll()
   if not live_group_members(child.pid):break
   time.sleep(.05)
 child.poll()
 return {'reason':reason,'actions':actions,'native_exit_code':child.returncode,'live_owned_group_after':bool(live_group_members(child.pid))}

class RunnerState:
 def __init__(self):self.received=[];self.active_child=None;self.identity=None;self.phase='initializing';self.finalizing=False;self.cleaning=False;self.interrupted=False;self.spawning=False
 def handle_signal(self,signum,_frame):
  self.received.append({'signal':signal.Signals(signum).name,'number':signum,'time_unix':time.time(),'runner_PID':os.getpid(),'phase':self.phase,'owned_child_PID':None if self.active_child is None else self.active_child.pid,'sender':'unknown; no sender attribution claimed'})
  self.interrupted=True
  # Repeated signals cannot interrupt bounded owned cleanup or receipt finalization.
  if not self.finalizing and not self.cleaning and not self.spawning:raise RunnerInterrupted(signum)

def spawn_native(command,cwd,env,log,state):
 # Do not mask signals: masks would be inherited by the native child across exec.
 # Handler defers raising only until Popen ownership has been registered.
 state.spawning=True
 try:
  child=subprocess.Popen(command,cwd=cwd,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
  state.active_child=child;state.identity=start_tick(child.pid)
 finally:state.spawning=False
 if state.interrupted:raise RunnerInterrupted(state.received[0]['number'])
 return state.active_child

