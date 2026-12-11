#!/usr/bin/env python3
"""Private-only source overlay; source ready, not yet applied/compiled/run."""
from pathlib import Path
import argparse,shutil,subprocess
p=argparse.ArgumentParser();p.add_argument('checkout',type=Path);p.add_argument('--allow-shared-target',action='store_true',help='Explicit private-source-only opt-in to the ROOT target cache; never permits source aliases');a=p.parse_args();d=a.checkout.resolve();main=Path('/home/imad/Documents/ChatGPT/RoadRash').resolve()
if d==main or main in d.parents:raise SystemExit('refusing main checkout')
shared=(d/'target').exists() and (d/'target').resolve()==(main/'target').resolve()
if shared and not a.allow_shared_target:raise SystemExit('refusing shared main target without explicit --allow-shared-target')
for relative in ['src','src/lib.rs','src/game.rs']:
 path=d/relative
 if main==path.resolve() or main in path.resolve().parents or (path.is_file() and (main/relative).is_file() and path.samefile(main/relative)):raise SystemExit('refusing source alias to main: '+relative)
for relative in ['src/private_camera_probe.rs','src/private_camera_cases.rs','src/private_camera_tests.rs','src/bin/private_camera_schedule.rs']:
 if (d/relative).exists() or (d/relative).is_symlink():raise SystemExit('refusing existing overlay source: '+relative)
lib=d/'src/lib.rs';game=d/'src/game.rs';l=lib.read_text();g=game.read_text();anchor='    polish::install(&mut app);';needle='            p.fov = comfort.fov(player.speed, recovering);'
if l.count(anchor)!=1 or g.count(needle)!=1 or 'mod private_camera_probe;' in l:raise SystemExit('unexpected/already staged source')
signature='    network_poses: Query<&crate::online::replication::NetworkPose>,\n'
loop_anchor='    for (mut transform, mut projection) in &mut cameras {\n'
if g.count(signature)!=1 or g.count(loop_anchor)!=1:raise SystemExit('unexpected camera signature/loop')
producer='''
            if let Some(ref mut camera_probe)=camera_probe { camera_probe.0=Some(serde_json::json!({
                "followed_entity": player_entity.to_bits(), "followed_rider":player.id,
                "recovering": recovering, "focus": focus.to_array(),
                "shake_amplitude":race.shake,"comfort_shake":comfort.shake,"anti_nausea":comfort.anti_nausea,
                "heading_rotation":rotation.to_array(), "target":target.to_array(),
                "actual_goal_with_lead":(target+lead).to_array(),"lead":lead.to_array(),
                "anticipation":anticipation.to_array(),"shake":shake.to_array(),"follow":follow,"dt":dt,
                "fixed_overstep_fraction":fixed.overstep_fraction(),"fixed_elapsed_s":fixed.elapsed_secs_f64(),
                "actual_road":road.to_array(),"camera_input_local_matrix":probe_previous_camera.to_matrix().to_cols_array(),
                "look_target":look_target.to_array(),"snapped":snapped,"blend":blend,
                "after_collision_position":position.to_array(),"fov":p.fov,
                "camera_local_matrix":transform.to_matrix().to_cols_array()
            })); }'''
shutil.copyfile(Path(__file__).with_name('camera_probe.rs'),d/'src/private_camera_probe.rs')
shutil.copyfile(Path(__file__).with_name('cases.rs'),d/'src/private_camera_cases.rs')
lib.write_text('mod private_camera_probe;\npub use private_camera_probe::CameraDecision;\nmod private_camera_cases;\n'+l.replace(anchor,anchor+'\n    app.add_plugins(private_camera_probe::CameraProbe);\n    if std::env::var_os("ROADDASH_CAMERA_CASE").is_some() { app.add_plugins(private_camera_cases::CameraCases); }'))
g=g.replace(loop_anchor,loop_anchor+'        let probe_previous_camera=*transform;\n')
g=g.replace(signature,signature+'    mut camera_probe: Option<ResMut<crate::CameraDecision>>,\n')
shutil.copyfile(Path(__file__).with_name('camera_tests.rs'),d/'src/private_camera_tests.rs')
(d/'src/bin').mkdir(exist_ok=True)
shutil.copyfile(Path(__file__).with_name('external_schedule.rs'),d/'src/bin/private_camera_schedule.rs')
game.write_text(g.replace(needle,needle+producer)+'\n#[cfg(test)]\n#[path = "private_camera_tests.rs"]\nmod private_camera_tests;\n')
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',*[str(d/'src'/name) for name in ['lib.rs','game.rs','private_camera_probe.rs','private_camera_cases.rs','private_camera_tests.rs']]],check=True)
print('Staged private overlay; explicit_shared_ROOT_target='+str(shared and a.allow_shared_target)+'; main-source refusal preserved; no Cargo/native performed')
