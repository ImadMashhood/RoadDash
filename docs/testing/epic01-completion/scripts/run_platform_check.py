#!/usr/bin/env python3
"""Synthetic X11 client-window transport. No native/input/PCM action without --execute.
A command-file controller for one owned ordinary game; never an existing session.
"""
import argparse, array, ctypes as C, ctypes.util, hashlib, importlib.util, json, math
import os, pathlib, signal, struct, subprocess, sys, time

ROOT = pathlib.Path('/home/imad/Documents/ChatGPT/RoadRash')
STOP = False

def save(p, value):
    p.write_text(json.dumps(value, indent=2, allow_nan=False)+'\n')

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def kill_group(proc):
    if proc is None or proc.poll() is not None:
        return
    os.killpg(proc.pid, signal.SIGTERM)
    try: proc.wait(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(proc.pid, signal.SIGKILL); proc.wait(timeout=5)

def command_json(*args):
    return json.loads(subprocess.check_output(args, text=True, timeout=5))

def source_hash(root):
    paths=[root/'Cargo.toml',root/'Cargo.lock',root/'assets/models/motion.json',root/'docs/third_party/ASSETS.csv',root/'tools/run_racer_ai_checks.py']
    paths += [p for parent in ['src','crates','vendor'] for p in (root/parent).rglob('*') if p.is_file() and (p.suffix in ['.rs','.json','.wesl','.wgsl'] or p.name=='Cargo.toml')]
    paths += [p for p in (root/'content').rglob('*') if p.is_file()]
    files={str(p.relative_to(root)):sha(p)for p in sorted(set(paths))}
    return hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()

def audio_pid(value):
    if type(value)is int:return value if value>0 else None
    if isinstance(value,str)and value.isdecimal()and int(value)>0:return int(value)
    return None

def audio_index(value):
    if type(value)is int:return value if value>=0 else None
    if isinstance(value,str)and value.isdecimal():return int(value)
    return None

def resolve_owned_audio(inputs,clients,pid):
    """Pure strict ownership join; never choose by name or list position."""
    by_client={}
    for client in clients:
        index=audio_index(client.get('index'))
        if index is not None:by_client.setdefault(index,[]).append(client)
    matches=[];observations=[];direct_matches=0;linked_matches=0;conflicts=0;unattributed=0
    for stream in inputs:
        props=stream.get('properties',{});index=audio_index(stream.get('client'));linked=by_client.get(index,[])if index is not None else[]
        client=linked[0]if len(linked)==1 else None;cp=client.get('properties',{})if client else{}
        raw={'stream':props.get('application.process.id'),'client':cp.get('application.process.id'),'server_security':cp.get('pipewire.sec.pid')}
        ids={key:audio_pid(value)for key,value in raw.items()if value is not None}
        direct_matches+=ids.get('stream')==pid
        linked_matches+=ids.get('client')==pid or ids.get('server_security')==pid
        if len(linked)>1:reason='ambiguous client-index linkage';owned=False;conflicts+=1
        elif not ids:reason='no stream or linked-client PID evidence';owned=False;unattributed+=1
        elif any(value is None for value in ids.values())or len(set(ids.values()))!=1:
            reason='invalid or conflicting stream/client/security PID evidence';owned=False;conflicts+=1
        elif next(iter(ids.values()))!=pid:reason='different process';owned=False
        else:reason='consistent exact owned process';owned=True
        evidence={'stream_index':stream.get('index'),'client_index':stream.get('client'),'linked_client_found':client is not None,'linked_client_count':len(linked),'PID_evidence':ids,'owned':owned,'reason':reason,'stream_object_serial':props.get('object.serial'),'client_object_serial':cp.get('object.serial')}
        if len(observations)<16:observations.append(evidence)
        if owned:matches.append((stream,evidence))
    summary={'total_sink_inputs':len(inputs),'total_clients':len(clients),'direct_PID_match_count':direct_matches,'linked_PID_match_count':linked_matches,'resolved_owned_stream_count':len(matches),'conflicting_or_ambiguous_count':conflicts,'unattributed_count':unattributed,'first16_candidates':observations,'candidates_omitted':max(0,len(inputs)-16)}
    return matches,summary

class Attributes(C.Structure):
    _fields_=[('x',C.c_int),('y',C.c_int),('width',C.c_int),('height',C.c_int),('border_width',C.c_int),('depth',C.c_int),('visual',C.c_void_p),('root',C.c_ulong),('window_class',C.c_int),('bit_gravity',C.c_int),('win_gravity',C.c_int),('backing_store',C.c_int),('backing_planes',C.c_ulong),('backing_pixel',C.c_ulong),('save_under',C.c_int),('colormap',C.c_ulong),('map_installed',C.c_int),('map_state',C.c_int),('all_event_masks',C.c_long),('your_event_mask',C.c_long),('do_not_propagate_mask',C.c_long),('override_redirect',C.c_int),('screen',C.c_void_p)]

class ClientData(C.Union):
    _fields_=[('b',C.c_char*20),('s',C.c_short*10),('l',C.c_long*5)]
class ClientMessage(C.Structure):
    _fields_=[('type',C.c_int),('serial',C.c_ulong),('send_event',C.c_int),('display',C.c_void_p),('window',C.c_ulong),('message_type',C.c_ulong),('format',C.c_int),('data',ClientData)]
class CoreKeyEvent(C.Structure):
    _fields_=[('type',C.c_int),('serial',C.c_ulong),('send_event',C.c_int),('display',C.c_void_p),('window',C.c_ulong),('root',C.c_ulong),('subwindow',C.c_ulong),('time',C.c_ulong),('x',C.c_int),('y',C.c_int),('x_root',C.c_int),('y_root',C.c_int),('state',C.c_uint),('keycode',C.c_uint),('same_screen',C.c_int)]

class Event(C.Union):
    _fields_=[('type',C.c_int),('client',ClientMessage),('key',CoreKeyEvent),('padding',C.c_long*24)]

def core_key_event(display,window,root,code,pressed,root_x,root_y):
    """Build a core event for one explicit client; no global key state changes."""
    event=Event();key=event.key
    key.type=2 if pressed else 3;key.serial=0;key.send_event=True
    key.display=display;key.window=window;key.root=root;key.subwindow=0
    key.time=0;key.x=1;key.y=1;key.x_root=root_x;key.y_root=root_y
    key.state=0;key.keycode=code;key.same_screen=True
    return event

class X11:
    def __init__(self,pid):
        self.pid=pid; self.down=set(); self.previous=None; self.errors=[]
        self.x=C.CDLL(ctypes.util.find_library('X11'))
        ptr=C.c_void_p; win=C.c_ulong; integer=C.c_int; ulong=C.c_ulong
        signatures={
          'XOpenDisplay':([C.c_char_p],ptr),'XCloseDisplay':([ptr],integer),
          'XGetWindowAttributes':([ptr,win,C.POINTER(Attributes)],integer),
          'XGetWMProtocols':([ptr,win,C.POINTER(C.POINTER(ulong)),C.POINTER(integer)],integer),
          'XSendEvent':([ptr,win,integer,C.c_long,C.POINTER(Event)],integer),
          'XDefaultRootWindow':([ptr],win),'XInternAtom':([ptr,C.c_char_p,integer],ulong),
          'XGetWindowProperty':([ptr,win,ulong,C.c_long,C.c_long,integer,ulong,C.POINTER(ulong),C.POINTER(integer),C.POINTER(ulong),C.POINTER(ulong),C.POINTER(C.POINTER(C.c_ubyte))],integer),
          'XQueryTree':([ptr,win,C.POINTER(win),C.POINTER(win),C.POINTER(C.POINTER(win)),C.POINTER(C.c_uint)],integer),
          'XFree':([ptr],integer),'XGetInputFocus':([ptr,C.POINTER(win),C.POINTER(integer)],integer),
          'XSetInputFocus':([ptr,win,integer,ulong],integer),'XSync':([ptr,integer],integer),
          'XStringToKeysym':([C.c_char_p],ulong),'XKeysymToKeycode':([ptr,ulong],C.c_ubyte),
          'XTranslateCoordinates':([ptr,win,win,integer,integer,C.POINTER(integer),C.POINTER(integer),C.POINTER(win)],integer),
        }
        for name,(args,result)in signatures.items():f=getattr(self.x,name);f.argtypes=args;f.restype=result
        self.display=self.x.XOpenDisplay(None)
        if not self.display:raise RuntimeError('no X11 display; never fall back to desktop input')
        self.callback_type=C.CFUNCTYPE(integer,ptr,ptr)
        self.error_callback=self.callback_type(lambda _d,_e:self.errors.append('X11 protocol error')or 0)
        self.x.XSetErrorHandler.argtypes=[self.callback_type];self.x.XSetErrorHandler.restype=ptr
        self.old_error=self.x.XSetErrorHandler(self.error_callback)
        self.window=None
    def prop_pid(self,w):
        atom=self.x.XInternAtom(self.display,b'_NET_WM_PID',True)
        actual=C.c_ulong();fmt=C.c_int();n=C.c_ulong();remaining=C.c_ulong();data=C.POINTER(C.c_ubyte)()
        self.x.XGetWindowProperty(self.display,w,atom,0,1,False,6,C.byref(actual),C.byref(fmt),C.byref(n),C.byref(remaining),C.byref(data))
        try:return C.cast(data,C.POINTER(C.c_ulong))[0]if data and n.value==1 and fmt.value==32 else None
        finally:
            if data:self.x.XFree(data)
    def discover(self):
        root=self.x.XDefaultRootWindow(self.display);todo=[root];seen=set();matches=[]
        while todo and len(seen)<20000:
            w=todo.pop()
            if w in seen:continue
            seen.add(w)
            if self.prop_pid(w)==self.pid:
                attributes=Attributes()
                if self.x.XGetWindowAttributes(self.display,w,C.byref(attributes))and attributes.map_state==2:matches.append(w)
            rt=C.c_ulong();parent=C.c_ulong();kids=C.POINTER(C.c_ulong)();count=C.c_uint()
            if self.x.XQueryTree(self.display,w,C.byref(rt),C.byref(parent),C.byref(kids),C.byref(count)):
                todo.extend(kids[i]for i in range(count.value))
            if kids:self.x.XFree(kids)
        self.x.XSync(self.display,False)
        if self.errors:raise RuntimeError('X11 errors during discovery')
        if len(matches)!=1:raise RuntimeError('require exactly one client window owned by game PID: '+str(matches))
        self.window=matches[0];return self.window
    def focus(self):
        w=C.c_ulong();revert=C.c_int();self.x.XGetInputFocus(self.display,C.byref(w),C.byref(revert));return w.value,revert.value
    def validate(self,focused=False):
        if not self.window or self.prop_pid(self.window)!=self.pid:raise RuntimeError('owned client identity lost')
        attributes=Attributes()
        if not self.x.XGetWindowAttributes(self.display,self.window,C.byref(attributes))or attributes.map_state!=2:raise RuntimeError('owned client not viewable')
        if focused and self.focus()[0]!=self.window:raise RuntimeError('owned focus lost')
        self.x.XSync(self.display,False)
        if self.errors:raise RuntimeError('X11 protocol error; fail closed')
    def begin(self):
        self.validate();self.previous=self.focus()
        self.x.XSetInputFocus(self.display,self.window,1,0);self.x.XSync(self.display,False)
        self.validate(True)
        # Focus helps ordinary Winit handling. Event delivery itself is always
        # addressed to the verified client, even if focus changes after this.
    def _send_key_code(self,code,pressed,cleanup=False):
        if cleanup:
            if not self.window or self.prop_pid(self.window)!=self.pid:
                raise RuntimeError('synthetic release target no longer owned; no global fallback')
        else:self.validate()
        attrs=Attributes()
        if not self.x.XGetWindowAttributes(self.display,self.window,C.byref(attrs)):
            raise RuntimeError('owned key target attributes unavailable')
        root_x=C.c_int();root_y=C.c_int();child=C.c_ulong()
        if not self.x.XTranslateCoordinates(self.display,self.window,attrs.root,1,1,C.byref(root_x),C.byref(root_y),C.byref(child)):
            raise RuntimeError('owned window/root coordinate translation failed')
        event=core_key_event(self.display,self.window,attrs.root,code,pressed,root_x.value,root_y.value)
        # Empty mask sends ONLY to the client that created this destination.
        # No propagation, keyboard grab, XTest, global device state or fallback.
        ok=self.x.XSendEvent(self.display,self.window,False,0,C.byref(event))
        self.x.XSync(self.display,False)
        if not ok or self.errors:raise RuntimeError('targeted synthetic X11 key send failed')
        return {'transport':'XSendEvent core synthetic client-window event','window':self.window,'root':attrs.root,'subwindow':0,'event_type':event.key.type,'keycode':code,'pressed':pressed,'state':0,'time':0,'coords':[1,1,root_x.value,root_y.value],'same_screen':True,'propagate':False,'event_mask':0,'monotonic':time.monotonic(),'XSendEvent_return':ok,'global_device_state_changed':False}
    def key(self,name,pressed):
        self.validate()
        code=int(self.x.XKeysymToKeycode(self.display,self.x.XStringToKeysym(name.encode())))
        if not code:raise RuntimeError('unmapped keysym '+name)
        if pressed:
            if code in self.down:raise RuntimeError('duplicate runner-owned synthetic press')
            self.down.add(code) # Attempt matching targeted release even on error.
        elif code not in self.down:raise RuntimeError('release not owned by runner')
        result=self._send_key_code(code,pressed)
        if not pressed:self.down.discard(code)
        result['keysym']=name
        return result
    def window_close(self):
        self.validate()
        if self.down:raise RuntimeError('no close while runner owns synthetic game keys')
        protocols=self.x.XInternAtom(self.display,b'WM_PROTOCOLS',True)
        delete=self.x.XInternAtom(self.display,b'WM_DELETE_WINDOW',True)
        entries=C.POINTER(C.c_ulong)();count=C.c_int()
        ok=self.x.XGetWMProtocols(self.display,self.window,C.byref(entries),C.byref(count))
        try:supported=[int(entries[i])for i in range(count.value)]if ok and entries else[]
        finally:
            if entries:self.x.XFree(entries)
        if not protocols or not delete or delete not in supported:raise RuntimeError('owned client lacks WM_DELETE_WINDOW; no force-close fallback')
        event=Event();event.client.type=33;event.client.serial=0;event.client.send_event=True
        event.client.display=self.display;event.client.window=self.window;event.client.message_type=protocols;event.client.format=32
        event.client.data.l[0]=delete;event.client.data.l[1]=0
        self.validate()
        result=self.x.XSendEvent(self.display,self.window,False,0,C.byref(event));self.x.XSync(self.display,False)
        if not result or self.errors:raise RuntimeError('owned WM_DELETE_WINDOW send failed')
        return {'protocol':'WM_PROTOCOLS/WM_DELETE_WINDOW','protocol_supported':True,'PID':self.pid,'window':self.window,'XSendEvent_return':result,'monotonic':time.monotonic(),'kind':'normal OS client close request; not frontend Quit and not forced termination'}
    def end(self):
        cleanup={'released_codes':[],'focus_restored':False,'errors':[],'release_scope':'only runner-owned synthetic game keys; no global device events'}
        for code in list(self.down):
            try:
                result=self._send_key_code(code,False,cleanup=True)
                cleanup['released_codes'].append(result);self.down.discard(code)
            except BaseException as error:
                cleanup['errors'].append('targeted release: '+repr(error))
        if self.previous and self.prop_pid(self.window)==self.pid and self.focus()[0]==self.window:
            self.x.XSetInputFocus(self.display,self.previous[0],self.previous[1],0);self.x.XSync(self.display,False)
            cleanup['focus_restored']=not self.errors
        cleanup['errors'].extend(self.errors);self.previous=None
        return cleanup
    def close(self):
        if self.display:
            self.end();self.x.XCloseDisplay(self.display);self.display=None

class Runner:
    def __init__(self,args):
        self.a=args;self.raw=args.output.resolve();self.raw.mkdir(parents=True,exist_ok=False)
        self.proc=None;self.recorder=None;self.x=None;self.records=[];self.last_image=None
        self.result={'wrapper_pid':os.getpid(),'runner_path':str(pathlib.Path(__file__).resolve()),'runner_sha256':sha(pathlib.Path(__file__)),'runner_argv':list(sys.argv),'status':'INCOMPLETE','input_passed':False,'audio_passed':False,'records':self.records,'input_transport':'synthetic X11 client-window to Winit to Bevy; not physical keyboard/device input','limits':'Targeted synthetic X11 window transport and owned-process digital output only; no physical hearing/keyboard/feel/performance claim.'}
    def alive(self):
        if hasattr(self,'deadline')and time.monotonic()>self.deadline:raise RuntimeError('180s session deadline')
        if STOP or self.proc.poll()is not None:raise RuntimeError('stop requested or owned native exited')
        if pathlib.Path('/proc/'+str(self.proc.pid)+'/stat').read_text().split()[21]!=self.start_tick:raise RuntimeError('PID start identity changed')
    def rows(self):
        paths=list((self.raw/'performance').glob('*'+str(self.proc.pid)+'*.jsonl'))
        if len(paths)!=1:return []
        rows=[]
        lines=paths[0].read_text().splitlines()
        for index,line in enumerate(lines):
            if index<max(0,len(lines)-30):continue
            try:
                value=json.loads(line);value['_platform_log_row_index']=index;rows.append(value)
            except json.JSONDecodeError:pass
        return rows
    def player(self,row):return next((r for r in row.get('rider_pace',[])if r.get('id')==0),{})
    def timing(self,rows):
        names=['_platform_log_row_index','schema_version','frames','fixed_steps','elapsed_s','race_elapsed_s','racing','window_wall_ms_per_frame','wall_average_ms','wall_p95_ms','measurement']
        samples=[{k:r.get(k)for k in names}for r in rows]
        windows=[]
        for r in rows:
            if all(isinstance(r.get(k),(int,float))for k in ['frames','fixed_steps','window_wall_ms_per_frame']):
                windows.append({'log_row_index':r.get('_platform_log_row_index'),'render_frames_in_window':r['frames'],'fixed_steps_in_window':r['fixed_steps'],'reconstructed_window_wall_ms':r['frames']*r['window_wall_ms_per_frame'],'scope':'window counters reset at every logger emission; no cumulative frame/fixed-step subtraction or display-jitter claim'})
        return {'samples':samples,'window_metadata':windows,'claim':'ordinary logger window counters/wall average only; independent60Hz correctness still rests on explicit source/domain tests, not inferred display timing'}
    def acknowledge_image(self,c):
        if not self.last_image or c.get('observed_screenshot_sha256')!=self.last_image['sha256']or time.monotonic()-self.last_image['monotonic']>45:
            raise RuntimeError('fresh root-reviewed app screenshot acknowledgement required')
        return dict(self.last_image)
    def os_close(self,c):
        self.alive();ack=self.acknowledge_image(c)
        return {'action':'os_close','acknowledged_screenshot':ack,'request':self.x.window_close(),'kind':'OS window close; distinct from frontend quit','timing_metadata':self.timing(self.rows())}
    def screenshot(self,label):
        self.alive();self.x.validate();p=self.raw/(label+'.png')
        subprocess.run(['import','-window',str(self.x.window),str(p)],check=True,timeout=5)
        from PIL import Image
        with Image.open(p)as im:im.load();size=list(im.size)
        self.last_image={'file':str(p),'sha256':sha(p),'size':size,'monotonic':time.monotonic()};return self.last_image
    def observe(self):
        rows=self.rows();return {'action':'observe','window':self.x.window,'PID':self.proc.pid,'screenshot':self.screenshot('observe-'+str(len(self.records))),'latest_perf':rows[-1]if rows else None,'timing_metadata':self.timing(rows)}
    def start(self,c):
        # A root-reviewed screenshot acknowledges one exact menu step; no loops.
        self.acknowledge_image(c)
        if c.get('observed_screen')not in ['Splash','Main','Rider','Street','Courses','Garage','Starting','Paused','Results','Quit']:
            raise RuntimeError('explicit normal frontend state required')
        key=c.get('key')
        if key not in ['Return','Down','Up','Left','Right','Escape']:raise RuntimeError('single navigation key only')
        events=[];self.x.begin()
        try:
            events.append(self.x.key(key,True));time.sleep(.1);events.append(self.x.key(key,False))
        finally:cleanup=self.x.end()
        return {'action':'start','root_observed_screen':c['observed_screen'],'events':events,'cleanup':cleanup}
    def control(self):
        before=self.rows();baseline=before[-2:]
        if len(baseline)!=2 or any(not r.get('racing')or self.player(r).get('recovery_stage')!='Riding'or self.player(r).get('throttle')is not False or self.player(r).get('brake')is not False for r in baseline):
            raise RuntimeError('require two ordinary Racing/Riding released-input baseline rows')
        if baseline[0].get('_platform_log_row_index')==baseline[1].get('_platform_log_row_index'):raise RuntimeError('distinct baseline rows required')
        begin_frame=baseline[-1]['_platform_log_row_index'];events=[];self.x.begin()
        try:
            events.append(self.x.key('w',True));deadline=time.monotonic()+3.2
            while time.monotonic()<deadline:self.alive();self.x.validate(True);time.sleep(.05)
            held=[r for r in self.rows()if r.get('_platform_log_row_index',-1)>begin_frame]
            events.append(self.x.key('w',False));release_frame=max([r.get('_platform_log_row_index',-1)for r in self.rows()]+[begin_frame]);deadline=time.monotonic()+5
            while time.monotonic()<deadline:
                self.alive();self.x.validate(True)
                after=[r for r in self.rows()if r.get('_platform_log_row_index',-1)>release_frame]
                if len(after)>=2:break
                time.sleep(.1)
            else:raise RuntimeError('missing two post-release rows')
        finally:cleanup=self.x.end()
        held_ok=[r for r in held if r.get('racing')and self.player(r).get('recovery_stage')=='Riding'and self.player(r).get('throttle')is True and self.player(r).get('effective_throttle',0)>0]
        released_ok=all(r.get('racing')and self.player(r).get('wasted')is None and self.player(r).get('throttle')is False and self.player(r).get('recovery_stage')=='Riding'for r in after[:2])
        progress=self.player(held_ok[-1]).get('progress_m',0)-self.player(baseline[-1]).get('progress_m',0)if held_ok else 0
        passed=len(held_ok)>=2 and released_ok and progress>0 and not cleanup['errors']
        self.result['input_passed']=passed
        row={'action':'control','passed':passed,'events':events,'baseline':baseline,'held':held,'released':after[:2],'progress_delta_m':progress,'cleanup':cleanup,'timing_metadata':self.timing(baseline+held+after[:2])}
        if not passed:row['failure']='sustained input/actual ordinary response or release missing'
        return row
    def own_stream(self):
        self.alive();inputs=command_json('pactl','-f','json','list','sink-inputs')
        clients=command_json('pactl','-f','json','list','clients')
        own,summary=resolve_owned_audio(inputs,clients,self.proc.pid)
        summary.update(monotonic=time.monotonic(),owned_PID=self.proc.pid,owned_process_start_tick=self.start_tick)
        checks=self.result.setdefault('audio_ownership_checks',[])
        if len(checks)<32:checks.append(summary)
        else:self.result['audio_ownership_checks_omitted']=self.result.get('audio_ownership_checks_omitted',0)+1
        # Persist exact counts/reasons even when the first preflight fails.
        save(self.raw/'receipt.json',self.result)
        if len(own)!=1:
            raise RuntimeError('require exactly one strictly PID-owned playback stream; resolved='+str(len(own))+', direct='+str(summary['direct_PID_match_count'])+', linked='+str(summary['linked_PID_match_count'])+'; never first/name-only fallback')
        selected,evidence=own[0]
        sinks=command_json('pactl','-f','json','list','sinks');sink=next((r for r in sinks if r['index']==selected['sink']),None)
        if not sink or not sink.get('monitor_source'):raise RuntimeError('explicit owned-stream monitor unavailable')
        return selected,sink,evidence
    def audio(self):
        own,sink,ownership=self.own_stream();pcm=self.raw/'owned-process-output.s16le';err=self.raw/'recorder.stderr'
        cmd=['parec','--device='+sink['monitor_source'],'--monitor-stream='+str(own['index']),'--raw','--format=s16le','--rate=48000','--channels=2',str(pcm)]
        identities=[]
        try:
            with err.open('w')as stream:self.recorder=subprocess.Popen(cmd,stdout=subprocess.DEVNULL,stderr=stream,start_new_session=True)
            deadline=time.monotonic()+3
            while time.monotonic()<deadline:
                self.alive()
                if self.recorder.poll()is not None:raise RuntimeError('per-stream recorder exited; no mix fallback')
                current,current_sink,current_ownership=self.own_stream()
                if current['index']!=own['index']or current_sink['index']!=sink['index']or any(current_ownership.get(k)!=ownership.get(k)for k in ['client_index','stream_object_serial','client_object_serial','PID_evidence']):raise RuntimeError('owned audio stream/client/routing identity changed')
                identities.append({'index':current['index'],'sink':current['sink'],'process_id':self.proc.pid,'ownership':current_ownership});time.sleep(.2)
        finally:kill_group(self.recorder)
        stderr=err.read_text()
        unexpected=[line for line in stderr.splitlines()if line.strip()not in ['', 'Got signal, exiting.']]
        if unexpected:raise RuntimeError('recorder warning/error retained; isolation/capture not accepted: '+str(unexpected)[:500])
        if not pcm.is_file()or pcm.stat().st_size==0 or pcm.stat().st_size>48000*2*2*5:raise RuntimeError('invalid bounded PCM length')
        data=array.array('h');data.frombytes(pcm.read_bytes())
        if sys.byteorder!='little':data.byteswap()
        if len(data)%2:raise RuntimeError('partial stereo PCM frame')
        channels=[]
        for k in range(2):
            values=data[k::2];channels.append({'samples':len(values),'nonzero':sum(v!=0 for v in values),'rms':math.sqrt(sum(float(v)*v for v in values)/len(values))/32768,'peak':max(map(abs,values))/32768})
        passed=all(r['nonzero']>0 and math.isfinite(r['rms'])and r['rms']>0 for r in channels)
        self.result['audio_passed']=passed
        props=sink.get('properties',{})
        return {'action':'audio','passed':passed,'recorder_intentionally_stopped':True,'recorder_exit_code':self.recorder.returncode,'recorder_stderr':stderr,'capture':'explicit Pulse --monitor-stream only; no sink-wide fallback','isolation_basis':'Pulse per-stream API request plus continuously verified exact owned PID/stream/sink; no independent PipeWire link-graph verification','stream_index':own['index'],'ownership_evidence':ownership,'sink_index':sink['index'],'device_description':props.get('device.description'),'device_api':props.get('device.api'),'device_virtual':props.get('node.virtual'),'sink_sample_specification':sink.get('sample_specification'),'monitor_identifier_sha256':hashlib.sha256(sink['monitor_source'].encode()).hexdigest(),'recording_format':'s16le stereo48000Hz','PCM_sha256':sha(pcm),'PCM_bytes':pcm.stat().st_size,'channels':channels,'identity_observations':identities,'physical_audibility_claim':False}
    def run(self):
        self.deadline=time.monotonic()+180
        self.result['source_before']=source_hash(self.a.root);self.result['binary_before']=sha(self.a.binary)
        if self.result['source_before']!=self.a.source_sha256 or self.result['binary_before']!=self.a.sha256:raise RuntimeError('frozen source/binary mismatch')
        env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')}
        env.update(ROADDASH_TRACK='hills',ROADDASH_VEHICLE='dynamic',ROADDASH_RACE_SEED='25',ROADDASH_QUALITY='high',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_SAVE_DIR=str(self.raw/'save'),ROADDASH_SETTINGS=str(self.raw/'settings.json'),ROADDASH_LOG_DIR=str(self.raw/'performance'),RUST_LOG='warn,bevy_render::renderer=info')
        self.result['native_command']=[str(self.a.binary)]
        self.result['launch_overrides']={k:v for k,v in env.items()if k.startswith('ROADDASH_')or k=='RUST_LOG'}
        with(self.raw/'native.log').open('w')as log:self.proc=subprocess.Popen([str(self.a.binary)],cwd=self.raw,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
        self.start_tick=pathlib.Path('/proc/'+str(self.proc.pid)+'/stat').read_text().split()[21];self.x=X11(self.proc.pid)
        deadline=time.monotonic()+45
        while True:
            self.alive()
            try:self.x.discover();break
            except RuntimeError:
                if time.monotonic()>deadline:raise
                time.sleep(.2)
        self.records.append(self.observe());save(self.raw/'receipt.json',self.result)
        offset=0;deadline=self.deadline
        while time.monotonic()<deadline:
            if self.proc.poll()is not None:
                self.result['native_exit_code']=self.proc.returncode
                return
            self.alive()
            if self.a.commands.exists():
                commands=self.a.commands.read_text().splitlines()
                while offset<len(commands):
                    c=json.loads(commands[offset]);offset+=1
                    action=c.get('action')
                    if action=='finish':
                        # Root must request ordinary frontend quit; never silently kill to claim clean exit.
                        limit=min(self.deadline,time.monotonic()+20)
                        while self.proc.poll()is None and time.monotonic()<limit:time.sleep(.1)
                        self.result['native_exit_code']=self.proc.poll()
                        return
                    if action=='observe':row=self.observe()
                    elif action=='start':row=self.start(c)
                    elif action=='control':row=self.control()
                    elif action=='audio':row=self.audio()
                    elif action=='os_close':row=self.os_close(c)
                    else:raise RuntimeError('unknown action')
                    self.records.append(row);save(self.raw/'receipt.json',self.result)
                    if row.get('passed')is False:raise RuntimeError('contract failed; stop before next step')
            time.sleep(.1)
        raise RuntimeError('180s session deadline')
    def finish(self,error=None):
        cleanup_errors=[]
        if self.x:
            try:
                self.result['final_key_cleanup']=self.x.end()
                cleanup_errors.extend(self.result['final_key_cleanup'].get('errors',[]))
            except BaseException as e:cleanup_errors.append('key/focus cleanup: '+repr(e))
            finally:
                try:self.x.close()
                except BaseException as e:cleanup_errors.append('display cleanup: '+repr(e))
        for proc in [self.recorder,self.proc]:
            try:kill_group(proc)
            except BaseException as e:cleanup_errors.append('process cleanup: '+repr(e))
        if self.proc:self.result['native_exit_code']=self.proc.returncode
        self.result['error']=error;self.result['cleanup_errors']=cleanup_errors
        try:self.result['source_after']=source_hash(self.a.root);self.result['binary_after']=sha(self.a.binary)
        except BaseException as e:self.result['attestation_error']=repr(e)
        clean=self.result.get('native_exit_code')==0
        log=(self.raw/'native.log').read_text(errors='replace')if(self.raw/'native.log').exists()else''
        self.result['runtime_ERROR_lines']=[r for r in log.splitlines()if ' ERROR 'in r]
        self.result['status']='PASS'if not error and not cleanup_errors and clean and self.result['input_passed']and self.result['audio_passed']and not self.result['runtime_ERROR_lines']and self.result.get('source_after')==self.result.get('source_before')and self.result.get('binary_after')==self.result.get('binary_before')else'FAILED_OR_INCOMPLETE'
        save(self.raw/'receipt.json',self.result)

def self_test():
    """Pure ABI/target mocks. Never opens a display or sends native input."""
    assert C.sizeof(Event)==24*C.sizeof(C.c_long)
    for pressed in [True,False]:
        event=core_key_event(123,456,789,25,pressed,101,202)
        assert event.type==(2 if pressed else 3)
        key=event.key
        assert (key.window,key.root,key.subwindow,key.time,key.state,key.keycode)==(456,789,0,0,0,25)
        assert (key.x,key.y,key.x_root,key.y_root,key.same_screen,key.send_event)==(1,1,101,202,1,1)
    class Fake:
        def __init__(self):self.calls=[];self.focus_changes=[]
        def XGetWindowAttributes(self,d,w,attrs):
            C.cast(attrs,C.POINTER(Attributes)).contents.root=789;return 1
        def XTranslateCoordinates(self,d,w,root,x,y,xr,yr,child):
            C.cast(xr,C.POINTER(C.c_int)).contents.value=101
            C.cast(yr,C.POINTER(C.c_int)).contents.value=202
            C.cast(child,C.POINTER(C.c_ulong)).contents.value=0;return 1
        def XSendEvent(self,d,w,propagate,mask,event):
            copy=Event.from_buffer_copy(C.string_at(event,C.sizeof(Event)))
            self.calls.append((w,propagate,mask,copy));return 1
        def XSync(self,*args):return 0
        def XStringToKeysym(self,name):return 119
        def XKeysymToKeycode(self,*args):return 25
        def XSetInputFocus(self,*args):self.focus_changes.append(args)
    x=X11.__new__(X11);x.x=Fake();x.pid=99;x.display=123;x.window=456;x.errors=[];x.down=set();x.previous=None
    x.validate=lambda focused=False:None;x.prop_pid=lambda w:99 if w==456 else None
    # Simulated unrelated focus does not redirect the explicit destination.
    x.focus=lambda:(888,1)
    down=x.key('w',True);up=x.key('w',False)
    assert not x.down and down['transport'].startswith('XSendEvent')and up['event_type']==3
    assert [(w,propagate,mask,e.key.type,e.key.window)for w,propagate,mask,e in x.x.calls]==[(456,False,0,2,456),(456,False,0,3,456)]
    x.down={25};cleanup=x.end()
    assert len(cleanup['released_codes'])==1 and not x.down and x.x.calls[-1][3].key.type==3
    assert x.x.calls[-1][0]==456 and not x.x.focus_changes
    before=len(x.x.calls);x.down={25};x.prop_pid=lambda w:100
    failed=x.end();assert failed['errors']and len(x.x.calls)==before
    # There is intentionally no XTest/grab/device-emulation method in this mock.
    def owned(streams,clients,expected,reason=None):
        matches,summary=resolve_owned_audio(streams,clients,99)
        assert len(matches)==summary['resolved_owned_stream_count']==expected
        if reason:assert any(reason in row['reason']for row in summary['first16_candidates'])
        return summary
    own_client={'index':7,'properties':{'application.process.id':'99','pipewire.sec.pid':'99','object.serial':'77'}}
    stream={'index':8,'client':'7','sink':3,'properties':{'object.serial':'88'}}
    owned([stream],[own_client],1)
    owned([{'index':8,'properties':{'application.process.id':'99'}}],[],1)
    conflict=dict(stream,properties={'application.process.id':'100'})
    owned([conflict],[own_client],0,'conflicting')
    owned([dict(stream,properties={'application.name':'road-dash'})],[],0,'no stream')
    owned([stream,dict(stream,index=9)],[own_client],2)
    owned([stream],[own_client,dict(own_client)],0,'ambiguous')
    owned([dict(stream,client=None)],[dict(own_client,index=None)],0,'no stream')
    owned([dict(stream,properties={'application.process.id':True})],[own_client],0,'invalid')
    audio_controls=['linked-client PID plus consistent server security PID resolves missing stream PID','direct exact PID remains valid without a linked-client record','conflicting PID evidence is rejected','application name alone never attributes ownership','two owned streams remain two, never arbitrary selection','duplicate client-index records are rejected','missing indexes never join accidentally','malformed Boolean PID is rejected']
    return {'pure_controls_passed':4+len(audio_controls),'audio_controls':audio_controls,'controls':['CoreKeyEvent/union ABI and complete press/release fields','targeted owner-client delivery with propagateFalse/mask0 despite unrelated focus','finally releases only owned synthetic key to exact target','lost-PID release fails closed without send or global fallback'],'display_opened':False,'OS_input_sent':False,'native_launched':False,'audio_recorded':False}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--execute',action='store_true');p.add_argument('--self-test',action='store_true');p.add_argument('--root',type=pathlib.Path,default=ROOT);p.add_argument('--binary',type=pathlib.Path);p.add_argument('--sha256');p.add_argument('--source-sha256');p.add_argument('--output',type=pathlib.Path);p.add_argument('--commands',type=pathlib.Path)
    a=p.parse_args()
    if a.self_test:
        if a.execute:p.error('self-test and execute are separate')
        print(json.dumps(self_test(),indent=2));return
    if not a.execute:
        print(json.dumps({'status':'PREPARATION_ONLY_UNRUN','script_sha256':sha(pathlib.Path(__file__)),'actions':['observe','start one acknowledged navigation key','control sustainedW','audio own stream only','os_close acknowledged WM_DELETE_WINDOW','finish after ordinary quit'],'input_transport':'synthetic X11 client-window to Winit to Bevy, not physical keyboard/device events','no_native_input_or_recording':True},indent=2));return
    if not all([a.binary,a.sha256,a.source_sha256,a.output,a.commands]):p.error('explicit frozen binary/source hashes, unique output and commandfile required')
    if a.commands.exists()and a.commands.stat().st_size:p.error('commandfile must start empty; no stale input replay')
    global STOP
    signal_events=[]
    def stop(_n,_f):
        global STOP
        signal_events.append({'signal':_n,'name':signal.Signals(_n).name,'monotonic':time.monotonic(),'function':_f.f_code.co_name,'line':_f.f_lineno})
        STOP=True;raise KeyboardInterrupt
    for sig in [signal.SIGTERM,signal.SIGINT,signal.SIGHUP]:signal.signal(sig,stop)
    runner=Runner(a);runner.result['received_signals']=signal_events;error=None
    try:runner.run()
    except BaseException as e:error=repr(e)
    finally:
        for sig in [signal.SIGTERM,signal.SIGINT,signal.SIGHUP]:signal.signal(sig,signal.SIG_IGN)
        runner.finish(error)
    raise SystemExit(0 if runner.result['status']=='PASS'else 1)
if __name__=='__main__':main()
