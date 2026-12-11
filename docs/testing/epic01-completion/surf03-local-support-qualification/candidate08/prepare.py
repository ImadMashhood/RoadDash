from pathlib import Path
import subprocess,shutil,json,hashlib,difflib
R=Path('/home/imad/Documents/ChatGPT/RoadRash');B=R/'output/testing/epic01-surf03-candidate07-private/source';D=R/'output/testing/epic01-surf03-candidate08-private';S=D/'source';S.mkdir()
for n in ['src','crates','content']:subprocess.run(['cp','-a','--reflink=always',str(B/n),str(S/n)],check=True)
for n in ['Cargo.toml','Cargo.lock','LICENSE','rust-toolchain.toml']:shutil.copy2(B/n,S/n)
for n in ['vendor','assets','art']:(S/n).symlink_to((B/n).resolve(),target_is_directory=True)
for n in ['docs/testing/polish-12/pass07/roughness-fixture.json','docs/testing/part02-authoring/fold-fixtures.json','docs/testing/living-city-ai/fixtures/old-farm-rim-context.json','docs/testing/living-city-ai/fixtures/old-farm-rim-surfaces.json']:
 p=S/n;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(B/n,p)
p=S/'src/game.rs';g=p.read_text();go=g
g=g.replace('''    pub(super) assisted_query_anchor:''','''    assisted_query_anchor:''',1);p.write_text(g)
c=S/'crates/rr_core/src/contact.rs';co=c.read_text();t=co
anchor='''pub fn assisted_local_supported_height(root: f32, gap: f64, support: f64) -> Option<f32> {'''
assert anchor in t
t=t.replace(anchor,'''pub const ASSISTED_LOCAL_MAX_RISE: f32 = 0.35;

'''+anchor,1)
a=t.index(anchor);b=t.index('\n#[cfg(test)]',a)
body=t[a:b];assert body.count('f64::from(0.35f32)')==1
t=t[:a]+body.replace('f64::from(0.35f32)','f64::from(ASSISTED_LOCAL_MAX_RISE)')+t[b:]
c.write_text(t)
p=S/'src/game/driving.rs';old=p.read_text();t=old
a=t.index('fn assisted_anchor_plan(');b=t.index('// PRIVATE C5: the same',a)
h=t[a:b]
h=h.replace('''    Option<AssistedQueryAnchor>,
)''','''    Option<AssistedQueryAnchor>,
    bool,
)''',1)
h=h.replace('''return (None, None);''','''return (None, None, false);''')
# Exact formatting check makes preparation fail before compile if extraction diverges.
anchor='''    let mut origin = from.translation.y + 0.7;
    let mut window = None;
    let mut _reason = "new_or_key_invalidation";'''
replacement='''    // NEW C8 policy: inner acquisition uses the existing rise-bound constant,
    // never a new skin or a widened observation interval.
    let mut origin = from.translation.y + rr_core::contact::ASSISTED_LOCAL_MAX_RISE;
    let Some(initial_maximum) = rr_core::contact::assisted_anchored_query_range(
        from.translation.y, origin, (projected.rotation * Vec3::Y * minimum).y,
    ) else {
        return (None, None, true);
    };
    let mut window = Some(AssistedQueryWindow {
        root_start_y: origin,
        maximum: initial_maximum,
    });
    let mut _reason = if previous.is_some() {
        "key_invalidated_new_inner_acquisition"
    } else {
        "new_inner_acquisition"
    };'''
assert anchor in h;h=h.replace(anchor,replacement,1)
h=h.replace('''"window_invalidated_fresh_original_query"''','''"window_invalidated_new_inner_acquisition"''')
# Final tuple is returned only for a valid newly acquired/reused stationary window.
anchor='''            root_start_y: origin,
        }),
    )
}'''
assert anchor in h;h=h.replace(anchor,'''            root_start_y: origin,
        }),
        false,
    )
}''',1)
t=t[:a]+h+t[b:]
t=t.replace('''    let (next_window, anchor) = assisted_anchor_plan(''','''    let (next_window, anchor, inner_window_rejected) = assisted_anchor_plan(''',1)
a=t.index('''    let next = assisted_ground_plane(''',t.index('fn assisted_ground_plan('));b=t.index('''    Some(AssistedGroundPlan''',a)
oldnext=t[a:b]
newnext=oldnext.replace('''    let next = assisted_ground_plane(''','''    let next = if inner_window_rejected {
        None
    } else {
        assisted_ground_plane(''',1)
assert newnext.rstrip().endswith(';');newnext=newnext.rstrip()[:-1]+'''\n    };
'''
t=t[:a]+newnext+t[b:]
p.write_text(t)
subprocess.run(['rustfmt','--edition','2024',str(p),str(S/'src/game.rs'),str(c)],check=True)
for name,before,file in [('driving',old,p),('game',go,S/'src/game.rs'),('contact',co,c)]:
 (D/(name+'-candidate08.patch')).write_text(''.join(difflib.unified_diff(before.splitlines(True),file.read_text().splitlines(True),fromfile='candidate07/'+name,tofile='candidate08/'+name)))
pins={n:hashlib.sha256((S/n).read_bytes()).hexdigest()for n in ['src/game/driving.rs','src/game.rs','src/vehicle_tests.rs','crates/rr_core/src/contact.rs','Cargo.toml','Cargo.lock']}
(D/'SOURCE_PINS.json').write_text(json.dumps(pins,indent=2))
shutil.copy2(R/'output/testing/epic01-surf03-candidate08-proposal/PROTOCOL.md',D/'PROTOCOL.md')
(D/'PREPARATION.json').write_text(json.dumps({'status':'PRIVATE_C8_FROZEN_BEFORE_COMPILE','source_pins':pins,'original_test_bytes_unchanged':(S/'src/vehicle_tests.rs').read_bytes()==(B/'src/vehicle_tests.rs').read_bytes(),'newpolicy':'NEWstationaryacquisition uses same original .35f32 riseconstant +C7subsetclip; immediatefreshNEXT; no upperretry','reviewcleanup':'Rideranchorfield game-private matches type; DefaultNone unchanged','current_and_moving_queries':'sourceC5fresh, no changed window/hit rules','no_main_native_promotion':True},indent=2))
(D/'work').mkdir();(D/'compiler-temp').mkdir()
for old,new in [('compile.py','compile.py'),('staged.py','staged.py'),('original-controls.py','original-controls.py')]:
 s=(R/'output/testing/epic01-surf03-candidate07-private/work'/old).read_text().replace('candidate07','candidate08')
 (D/'work'/new).write_text(s)
s=(R/'output/testing/epic01-surf03-candidate07-private/check_fences.py').read_text().replace('candidate07-private','candidate08-private');(D/'check_fences.py').write_text(s)
print(D)
