// Rejected, unpromoted candidate validation. Expected positive FAILED; see captured-foot-slope-positive.txt.
// Reproducer requires the original standup test module context and experimental support-height delta.
#[test]
fn captured_valley_foot_follows_the_real_road_height_without_horizontal_burial() {
    let snapshot: serde_json::Value =
        serde_json::from_str(include_str!("valley_snapshot.json")).unwrap();
    let part = &snapshot["parts"][3];
    let position = Vec3::from_array(serde_json::from_value(part["position"].clone()).unwrap());
    let rotation = Quat::from_array(serde_json::from_value(part["rotation"].clone()).unwrap());
    let track = Track::from_json(include_str!("../../../content/tracks/valley.json")).unwrap();
    let chunks = (track.length / 80.).ceil() as usize;
    let chunk = (6324.228 / track.length * chunks as f32).floor() as usize;
    let (vertices, indices) = crate::environment::ribbon(
        &track,
        chunk as f32 * track.length / chunks as f32,
        (chunk + 1) as f32 * track.length / chunks as f32,
        2.5,
        0.,
        0.02,
    );
    let mut app = scene(track);
    let owner = owner(&mut app);
    app.world_mut().spawn((
        RigidBody::Fixed,
        world::Ground,
        Collider::trimesh(vertices, indices).unwrap(),
        Transform::IDENTITY,
    ));
    let foot = app
        .world_mut()
        .spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.1, 0.06, 0.16),
            Transform::from_translation(position).with_rotation(rotation),
            OwnedBody {
                owner,
                kind: BodyKind::Ragdoll,
            },
        ))
        .id();
    sync(&mut app);
    app.world_mut().run_system_once(move |ctx: ReadRapierContext| {
        let ctx = ctx.single().unwrap();
        let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| entity != owner && entity != foot;
        let filter = QueryFilter::default().exclude_sensors().predicate(&predicate);
        let support = |point: Vec3| {
            let (_, hit) = ctx.cast_ray_and_get_normal(point + Vec3::Y * 0.2, Vec3::NEG_Y, 4., true, filter).unwrap();
            (hit.point, hit.normal)
        };
        let initial = support(position);
        let horizontal = Vec3::new(1.1930999, 0., -0.11425781);
        let destination = support(position + horizontal);
        let center = (position + horizontal).with_y(destination.0.y + 0.98);
        let body = ctx.colliders.colliders.get(*ctx.colliders.entity2collider().get(&foot).unwrap()).unwrap();
        assert!(!actual_sweep_clear(&ctx, body, Vec3::ZERO, horizontal, initial, None, filter), "old horizontal-only route must reproduce the captured uphill collision");
        assert!(actual_prone_escape(&ctx, position, center, initial, destination, &|entity| entity == foot, None, filter), "support-following route must clear the actual captured road without skipping its collider");
    }).unwrap();
}
