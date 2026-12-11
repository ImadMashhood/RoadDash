
#[test]
#[ignore = "diagnostic compatibility matrix; never changes production tuning"]
fn compatibility_solver_matrix_probe() {
    for pgs in [false,true] {
        for ccd_off in [false,true] {
            for scenario in [lab::Scenario::EjectionHigh,lab::Scenario::Wall,lab::Scenario::HingeStress] {
                let mut app=lab::fixture(true,scenario);
                if pgs {
                    let world=app.world_mut();
                    let entries:Vec<_>=world.query::<(Entity,&AdditionalSolverIterations)>().iter(world).map(|(e,i)|(e,i.0)).collect();
                    for(e,n)in entries {world.entity_mut(e).remove::<AdditionalSolverIterations>().insert(AdditionalPgsIterations(n));}
                }
                if ccd_off {
                    app.add_systems(FixedUpdate,(|mut contexts: Query<&mut RapierContextSimulation>|{for mut context in &mut contexts {context.integration_parameters.max_ccd_substeps=0;}}).before(PhysicsSet::StepSimulation));
                }
                let r=lab::measure_app(app,true,scenario,900,|_,_,_|{});
                println!("COMPAT_PROBE pgs={pgs} ccd_off={ccd_off} scenario={} measurement={r:?}", scenario.name());
            }
        }
    }
}
