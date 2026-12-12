from pathlib import Path
import subprocess,shutil,json,hashlib,difflib
R=Path.cwd();B=R/'output/testing/epic01-surf03-candidate08-private/source';D=R/'output/testing/epic01-surf03-candidate08-soft-observer-private';S=D/'source';S.mkdir()
for n in ['src','crates','content']:subprocess.run(['cp','-a','--reflink=always',str(B/n),str(S/n)],check=True)
for n in ['Cargo.toml','Cargo.lock','LICENSE','rust-toolchain.toml']:shutil.copy2(B/n,S/n)
for n in ['vendor','assets','art']:(S/n).symlink_to((B/n).resolve(),target_is_directory=True)
for n in ['docs/testing/polish-12/pass07/roughness-fixture.json','docs/testing/part02-authoring/fold-fixtures.json','docs/testing/living-city-ai/fixtures/old-farm-rim-context.json','docs/testing/living-city-ai/fixtures/old-farm-rim-surfaces.json']:
 p=S/n;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(B/n,p)
p=S/'src/game/driving.rs';old=p.read_text();t=old
a=t.index('    // Existing intentional soft contact owns its original response/hop path.')
b=t.index('    let Some(_qualified_next)',a)
block=t[a:b]
block=block.replace('''    if support_motion_hit(''','''    let original_soft_hit = support_motion_hit(''',1).replace('''    )
    .is_some_and(legacy_soft)
    {
        return LocalGroundStep::Existing;
    }''','''    );
    if original_soft_hit.is_some_and(legacy_soft) {
        #[cfg(test)]
        if std::env::var("ROADDASH_SURF08_CONTACT_OBSERVER").is_ok_and(|v|v=="1") {
            eprintln!("SURF08_SOFT_DEFER {}",serde_json::json!({
                "owner":owner.to_bits(),"target":original_soft_hit.map(Entity::to_bits),
                "from":plan.from.translation.to_array(),"from_q":plan.from.rotation.to_array(),
                "requested":requested.translation.to_array(),"requested_q":requested.rotation.to_array(),
                "sdk_target":projected.translation.to_array(),"sdk_q":projected.rotation.to_array(),
            }));
        }
        return LocalGroundStep::Existing;
    }''',1)
assert block!=t[a:b];t=t[:a]+block+t[b:]
anchor='''                LocalGroundStep::Existing => {
                    local_ground_handled = false;
                }'''
replacement='''                LocalGroundStep::Existing => {
                    local_ground_handled = false;
                    #[cfg(test)]
                    if std::env::var("ROADDASH_SURF08_CONTACT_OBSERVER").is_ok_and(|v|v=="1") {
                        eprintln!("SURF08_EXISTING {}",serde_json::json!({
                            "owner":entity.to_bits(),"slot":r.id,"tick":clock.ticks,
                            "dynamic":dynamic,"hop_height":r.hop_height,"hop_velocity":r.hop_velocity,
                        }));
                    }
                }'''
assert t.count(anchor)==1;t=t.replace(anchor,replacement,1)
a=t.index('''            if !local_ground_handled && let Ok(ctx) = context.single() {''')
b=t.index('''            let mut final_rotation =''',a);block=t[a:b]
block=block.replace('''                let predicate =''','''                #[cfg(test)]
                if std::env::var("ROADDASH_SURF08_CONTACT_OBSERVER").is_ok_and(|v|v=="1") {
                    eprintln!("SURF08_ORIGINAL_FINAL_RAY {}",serde_json::json!({
                        "owner":entity.to_bits(),"slot":r.id,"tick":clock.ticks,"dynamic":dynamic,
                        "active":active,"destination_before":destination.to_array(),
                        "hop_height":r.hop_height,"hop_velocity":r.hop_velocity,
                        "range":1.2,"start":(destination+Vec3::Y*0.7).to_array(),
                    }));
                }
                let predicate =''',1)
block=block.replace('''if let Some((_, hit)) = ctx.cast_ray_and_get_normal(''','''if let Some((ground_entity, hit)) = ctx.cast_ray_and_get_normal(''',1)
anchor='''                    let height = destination.y + 0.7 - hit.time_of_impact;'''
block=block.replace(anchor,'''                    #[cfg(test)]
                    if std::env::var("ROADDASH_SURF08_CONTACT_OBSERVER").is_ok_and(|v|v=="1") {
                        eprintln!("SURF08_ORIGINAL_FINAL_RAY_HIT {}",serde_json::json!({
                            "owner":entity.to_bits(),"tick":clock.ticks,"Ground":ground_entity.to_bits(),
                            "toi":hit.time_of_impact,"normal":hit.normal.to_array(),
                        }));
                    }
'''+anchor,1)
t=t[:a]+block+t[b:];p.write_text(t)
v=S/'src/vehicle_tests.rs';vo=v.read_text();u=vo
a=u.index('fn mounted_bikes_jump_downed_bodies_without_horizontal_collision_loss()');b=u.index('\n#[test]',a)
block=u[a:b];block=block.replace('''            let mut app = app(1, 60);''','''            eprintln!("SURF08_SOFT_CASE_BEGIN {}",serde_json::json!({"adapter":format!("{adapter:?}"),"wreck":body==BodyKind::Wreck}));
            let mut app = app(1, 60);''',1)
anchor='''            let mut hopped = false;'''
block=block.replace(anchor,'''            eprintln!("SURF08_SOFT_ACTOR {}",serde_json::json!({"adapter":format!("{adapter:?}"),
                "wreck":body==BodyKind::Wreck,"owner":owner.to_bits(),"target":actor.to_bits(),
                "original_position":position.to_array(),"forward":forward.to_array()}));
'''+anchor,1)
anchor='''                "{label} target did not move"
            );'''
block=block.replace(anchor,anchor+'''
            let rider=app.world().get::<Rider>(owner).unwrap();
            eprintln!("SURF08_SOFT_CASE_PASS {}",serde_json::json!({
                "adapter":format!("{adapter:?}"),"wreck":body==BodyKind::Wreck,
                "owner":owner.to_bits(),"target":actor.to_bits(),"hopped":hopped,
                "peak_delta":peak-position.y,"past_target":(after-point).dot(forward),
                "target_displacement":(displaced-point).dot(forward),
                "health":rider.health,"scalar_speed":rider.speed,
                "motion":rider.motion_velocity.to_array(),
                "recovery":format!("{:?}",app.world().get::<Recovery>(owner).unwrap().stage),
            }));''',1)
assert block.count('SURF08_SOFT_CASE_PASS')==1;u=u[:a]+block+u[b:];v.write_text(u)
subprocess.run(['rustfmt','--edition','2024',str(p),str(v)],check=True)
for name,before,after in [('driving',old,p.read_text()),('vehicle_tests',vo,v.read_text())]:
 (D/(name+'-observer.patch')).write_text(''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='C8/'+name,tofile='C8-observer/'+name)))
(D/'PREPARATION.json').write_text(json.dumps({'scope':'ONE originalsoft/downedpositivefourcombinations, readonlyobserver; no algorithm/shape/options/input/assertion edits','source_sha256':{'driving':hashlib.sha256(p.read_bytes()).hexdigest(),'vehicle_tests':hashlib.sha256(v.read_bytes()).hexdigest()},'original_runtime_query_counts':{x:old.count(x)for x in ['ctx.cast_ray_and_get_normal(','support_motion_hit(']},'observed_runtime_query_counts':{x:p.read_text().count(x)for x in ['ctx.cast_ray_and_get_normal(','support_motion_hit(']},'extra_action_queries':0,'original_tests_assertions_and_setup_unchanged':True,'dynamic_limit':'Dynamic has no AssistedExisting/finalray branch; positive must pass withzeroAssisteddefer; no forcedack','no_main_or_native':True},indent=2))
(D/'compiler-temp').mkdir();(D/'work').mkdir()
s=(R/'output/testing/epic01-surf03-candidate08-private/work/compile.py').read_text().replace('candidate08-private','candidate08-soft-observer-private');(D/'work/compile.py').write_text(s)
print(D)
