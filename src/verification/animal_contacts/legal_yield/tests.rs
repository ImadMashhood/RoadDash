use super::*;
#[test]
fn real_s_w_off_edges_survive_zero_tick_frames_and_do_not_write_velocity() {
    use crate::controls::{Bindings, Controls};
    use bevy::input::{InputPlugin, InputSystems};
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::ZERO,
        ))
        .insert_resource(Bindings::parse(include_str!("../../../../content/input.json")).unwrap())
        .init_resource::<Controls>()
        .init_resource::<Race>()
        .init_resource::<crate::settings::Preferences>()
        .init_resource::<crate::settings::SettingsPanel>()
        .add_systems(PreUpdate, crate::controls::capture.after(InputSystems));
    app.world_mut().spawn(PrimaryWindow);
    let owner = app
        .world_mut()
        .spawn((
            Rider::new(0),
            Recovery::default(),
            Velocity::linear(Vec3::NEG_Z * rr_core::reverse::MAX_SPEED),
        ))
        .id();
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    app.update();
    let mut study = Study {
        owner,
        target: owner,
        stage: Stage::Waiting,
        origin: None,
        axis: Vec3::NEG_Z,
        press_tick: None,
        last_tick: None,
        s: false,
        w: false,
        transition_records: vec![],
        force_observations: vec![],
        transition_overflow: 0,
        remount_tick: None,
        fault: None,
    };
    let before = *app.world().get::<Velocity>(owner).unwrap();
    keys(app.world_mut(), &mut study, true, false);
    app.update();
    app.update();
    let held = app.world().resource::<Controls>().buffer.held;
    assert!(held.brake && !held.throttle);
    assert!(
        rr_core::reverse::acceleration(
            -rr_core::reverse::MAX_SPEED,
            held.throttle,
            held.brake,
            held.brake_strength(),
            1. / 60.
        )
        .is_some()
    );
    keys(app.world_mut(), &mut study, false, true);
    app.update();
    app.update();
    let held = app.world().resource::<Controls>().buffer.held;
    assert!(held.throttle && !held.brake);
    assert!(
        rr_core::reverse::acceleration(
            -rr_core::reverse::MAX_SPEED,
            held.throttle,
            held.brake,
            held.brake_strength(),
            1. / 60.
        )
        .is_none()
    );
    keys(app.world_mut(), &mut study, false, false);
    app.update();
    let held = app.world().resource::<Controls>().buffer.held;
    assert!(!held.throttle && !held.brake);
    assert_eq!(*app.world().get::<Velocity>(owner).unwrap(), before);
    assert!(!study.s && !study.w);
}

#[test]
fn force_ring_cannot_evict_edges_errors_or_stop_displacement_evidence() {
    let owner = Entity::PLACEHOLDER;
    let mut study = Study {
        owner,
        target: owner,
        stage: Stage::Waiting,
        origin: None,
        axis: Vec3::NEG_Z,
        press_tick: None,
        last_tick: None,
        s: false,
        w: false,
        transition_records: vec![],
        force_observations: vec![],
        transition_overflow: 0,
        remount_tick: None,
        fault: None,
    };
    row(&mut study, json!({"edge":"S pressed","tick":1}));
    for tick in 2..200 {
        row(&mut study, json!({"phase":"actual preforce","tick":tick}));
    }
    row(
        &mut study,
        json!({"edge":"S released/W pressed","actual_reverse_displacement_m":2.5}),
    );
    for tick in 200..400 {
        row(&mut study, json!({"phase":"actual preforce","tick":tick}));
    }
    row(&mut study, json!({"edge":"both OFF","tick":400}));
    row(
        &mut study,
        json!({"actual_stop_with_inputs_OFF":true,"actual_reverse_displacement_m":2.8}),
    );
    row(&mut study, json!({"error":"retained failure"}));
    assert_eq!(study.transition_records.len(), 5);
    assert_eq!(
        study.transition_records[1]["actual_reverse_displacement_m"],
        2.5
    );
    assert_eq!(
        study.transition_records[3]["actual_reverse_displacement_m"],
        2.8
    );
    assert_eq!(study.force_observations.len(), 96);
    assert_eq!(study.force_observations.last().unwrap()["tick"], 399);
    assert_eq!(study.transition_overflow, 0);
}

#[test]
fn prior_cow_foreign_history_remains_failed_but_only_new_events_abort_movement() {
    let owner = Entity::PLACEHOLDER;
    let mut foreign = vec![json!({"tick":10,"root1":101,"root2":102,"source":"CollisionEvent"})];
    let prior = foreign.clone();
    assert!(!new_foreign_after(&foreign, 30));
    assert!(!owner_contact_after(&[], &foreign, owner, 20));
    assert_eq!(
        foreign, prior,
        "diagnostic must not clear or rewrite prior safety failure"
    );
    assert!(
        !foreign.is_empty(),
        "original overall verifier still fails foreign-is-empty clause"
    );
    foreign.push(json!({"tick":31,"root1":101,"root2":102,"source":"CollisionEvent"}));
    assert!(
        new_foreign_after(&foreign, 30),
        "new post-press Cow-to-Cow collision also aborts"
    );
    let owner_event =
        vec![json!({"tick":25,"root1":owner.to_bits(),"root2":102,"source":"CollisionEvent"})];
    assert!(
        owner_contact_after(&owner_event, &prior, owner, 20),
        "owner contact since remount is new even before S press"
    );
    assert!(!owner_contact_after(&owner_event, &prior, owner, 26));
}
