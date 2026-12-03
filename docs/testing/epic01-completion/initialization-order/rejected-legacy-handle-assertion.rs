
#[test]
fn physical_attachment_containers_preserve_legacy_body_and_joint_initialization() {
    // Recorded from the accepted pre-extraction lab, with every solver/rig
    // setting unchanged. Backend handle order affects constraint convergence.
    for (scenario, expected_bodies, expected_joints) in [
        (
            lab::Scenario::Drop,
            [16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            [
                None,
                Some(5),
                Some(6),
                Some(7),
                Some(8),
                Some(9),
                Some(10),
                Some(11),
                Some(12),
                Some(13),
                Some(14),
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                Some(4),
            ],
        ),
        (
            lab::Scenario::HingeStress,
            [16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4],
            [
                None,
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                Some(7),
                Some(8),
                Some(9),
                Some(10),
                Some(11),
                Some(12),
                Some(13),
                Some(14),
            ],
        ),
    ] {
        let mut app = lab::fixture(true, scenario);
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let mut rows: Vec<_> = world
            .query::<(
                &Segment,
                &RapierRigidBodyHandle,
                &RapierColliderHandle,
                Option<&RapierImpulseJointHandle>,
            )>()
            .iter(world)
            .map(|(part, body, collider, joint)| {
                (
                    part.part,
                    body.0.into_raw_parts().0,
                    collider.0.into_raw_parts().0,
                    joint.map(|j| j.0.into_raw_parts().0),
                )
            })
            .collect();
        rows.sort_unstable_by_key(|row| row.0);
        println!("BIOMECH_LEGACY_HANDLE_ORDER {} {rows:?}", scenario.name());
        assert_eq!(rows.len(), 16);
        for (part, body, collider, joint) in rows {
            assert_eq!(
                body, expected_bodies[part],
                "body initialization order changed forpart{part}"
            );
            assert_eq!(
                collider,
                part as u32 + 1,
                "collider authoring order changed"
            );
            assert_eq!(
                joint, expected_joints[part],
                "joint initialization order changed forpart{part}"
            );
        }
    }
}
