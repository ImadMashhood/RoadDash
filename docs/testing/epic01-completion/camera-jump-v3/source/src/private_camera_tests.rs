//! Unrun actual-system controls for the PRIVATE overlay; no fabricated expected camera path.
use super::*;
fn fixture(hz: u32) -> App {
    let mut app = tests::simulation();
    for _ in 0..6 {
        app.update();
    }
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / f64::from(hz)),
    ));
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    let mut q = app.world_mut().query_filtered::<&Transform, With<Rider>>();
    let p = q.single(app.world()).expect("actual player").translation;
    app.world_mut().spawn((
        ChaseCamera,
        Camera::default(),
        Transform::from_translation(p + Vec3::new(0., 3., -6.)),
        Projection::Perspective(default()),
    ));
    app.add_systems(
        PostUpdate,
        camera.before(bevy::transform::TransformSystems::Propagate),
    );
    crate::private_camera_probe::install_test_observers(&mut app);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    app
}
#[test]
fn actual_production_camera_records_zero_one_ticks_and_preserves_actual_body_bits() {
    for hz in [120, 144] {
        let mut app = fixture(hz);
        for _ in 0..hz * 3 {
            app.update();
        }
        let report = crate::private_camera_probe::observed_test_report(app.world());
        let rows = report["rows"].as_array().unwrap();
        let states = report["body_states_exact_u32_bits"].as_array().unwrap();
        assert!(rows.iter().any(|r| r["fixed_tick_delta"] == 0));
        assert!(rows.iter().any(|r| r["fixed_tick_delta"] == 1));
        assert!(rows.iter().all(
            |r| r["authoritative_body_transform_velocity_unchanged_during_presentation"] == true
        ));
        for row in rows {
            let before = row["body_state_before"].as_u64().unwrap() as usize;
            let after = row["body_state_after"].as_u64().unwrap() as usize;
            assert_eq!(states[before], states[after]);
            let anchors = &row["input_anchors_before_camera"];
            let source = anchors["sources"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["rider_entity"] == row["production_decision"]["followed_entity"])
                .unwrap();
            let read = |v: &serde_json::Value| {
                Vec3::new(
                    v[0].as_f64().unwrap() as f32,
                    v[1].as_f64().unwrap() as f32,
                    v[2].as_f64().unwrap() as f32,
                )
            };
            let previous = read(&source["previous_translation"]);
            let current = read(&source["current_translation"]);
            let alpha = anchors["fixed_overstep_fraction"].as_f64().unwrap() as f32;
            let observed_focus = read(&row["production_decision"]["focus"]);
            let anchored_focus = previous.lerp(current, alpha) + Vec3::Y * 1.2;
            let tolerance = 0.0001 + anchored_focus.abs().max_element() * 0.0000002;
            assert!(
                observed_focus.distance(anchored_focus) <= tolerance,
                "actual focus is quantized or disagrees with separately observed history/alpha"
            );

            assert_eq!(
                row["camera"]["local_matrix"], row["production_decision"]["camera_local_matrix"],
                "another producer overrode camera"
            );
            assert!(
                row["camera"]["final_propagated_matrix"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|v| v.as_f64().unwrap().is_finite())
            );
        }
    }
}
#[test]
fn actual_presentation_only_camera_override_is_detected_without_body_writes() {
    let mut app = fixture(144);
    app.add_systems(
        PostUpdate,
        (|mut cameras: Query<&mut Transform, With<ChaseCamera>>| {
            for mut t in &mut cameras {
                t.translation.x += 0.25;
            }
        })
        .after(camera)
        .before(bevy::transform::TransformSystems::Propagate),
    );
    for _ in 0..24 {
        app.update();
    }
    let report = crate::private_camera_probe::observed_test_report(app.world());
    let rows = report["rows"].as_array().unwrap();
    assert!(rows.iter().any(|r|r["camera"]["local_matrix"]!=r["production_decision"]["camera_local_matrix"]));
    assert!(
        rows.iter().all(
            |r| r["authoritative_body_transform_velocity_unchanged_during_presentation"] == true
        )
    );
}
