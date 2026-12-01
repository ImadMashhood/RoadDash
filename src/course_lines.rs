//! Visible timing lines and roadside markers shared by all race courses.
use crate::{
    game::{Phase, Race},
    track::Track,
    world::{Art, part},
};
use bevy::prelude::*;

fn sign_face(label: &str) -> Mesh {
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    let width = (label.len() * 4 - 1) as f32;
    let pitch = 1.26 / width;
    for (index, letter) in label.bytes().enumerate() {
        let rows = match letter {
            b'D' => [6, 5, 5, 5, 6],
            b'E' => [7, 4, 6, 4, 7],
            b'F' => [7, 4, 6, 4, 4],
            b'H' => [5, 5, 7, 5, 5],
            b'I' => [7, 2, 2, 2, 7],
            b'N' => [5, 7, 7, 7, 5],
            b'S' => [7, 4, 7, 1, 7],
            _ => [0; 5],
        };
        for (row, bits) in rows.into_iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) == 0 {
                    continue;
                }
                let x = (index as f32 * 4. + col as f32 - width * 0.5) * pitch;
                let y = (2.5 - row as f32) * pitch;
                let r = pitch * 0.92;
                let i = points.len() as u32;
                points.extend([
                    Vec3::new(-x, y, -0.089),
                    Vec3::new(-x - r, y, -0.089),
                    Vec3::new(-x - r, y - r, -0.089),
                    Vec3::new(-x, y - r, -0.089),
                ]);
                triangles.extend([[i, i + 2, i + 1], [i, i + 3, i + 2]]);
            }
        }
    }
    crate::environment::mesh(&points, &triangles)
}

#[derive(Component)]
pub(crate) struct StarterFlag(Quat);

pub(crate) fn flag_signal(race: Res<Race>, mut flags: Query<(&StarterFlag, &mut Transform)>) {
    let angle = match race.phase {
        Phase::Garage | Phase::Countdown => -0.45,
        Phase::Racing => -0.45 + 1.60 * (race.elapsed / 0.28).clamp(0., 1.),
        Phase::Paused | Phase::Finished => return,
    };
    for (flag, mut transform) in &mut flags {
        transform.rotation = flag.0 * Quat::from_rotation_x(angle);
    }
}

fn starter(
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    art: &Art,
    base: Vec3,
    heading: Quat,
    dark: &Handle<StandardMaterial>,
) {
    let shirt = materials.add(Color::srgb(0.83, 0.25, 0.12));
    let skin = materials.add(Color::srgb(0.68, 0.43, 0.28));
    for (mesh, material, center, dimensions) in [
        (
            art.cube.clone(),
            dark.clone(),
            Vec3::new(-0.11, 0.46, 0.),
            Vec3::new(0.16, 0.91, 0.18),
        ),
        (
            art.cube.clone(),
            dark.clone(),
            Vec3::new(0.11, 0.46, 0.),
            Vec3::new(0.16, 0.91, 0.18),
        ),
        (
            art.cube.clone(),
            shirt,
            Vec3::new(0., 1.15, 0.),
            Vec3::new(0.40, 0.53, 0.22),
        ),
        (
            art.sphere.clone(),
            skin.clone(),
            Vec3::new(0., 1.58, 0.),
            Vec3::new(0.22, 0.26, 0.22),
        ),
    ] {
        part(
            commands,
            mesh,
            material,
            base + heading * center,
            dimensions,
            heading,
        );
    }
    let flag = commands
        .spawn((
            Name::new("Roadside starter flag"),
            StarterFlag(heading),
            Transform::from_translation(base + heading * Vec3::new(-0.20, 1.36, 0.)),
            Visibility::default(),
        ))
        .id();
    let arm = part(
        commands,
        art.cube.clone(),
        skin,
        Vec3::new(0., 0.16, 0.),
        Vec3::new(0.12, 0.34, 0.12),
        Quat::IDENTITY,
    );
    let pole = part(
        commands,
        art.cube.clone(),
        art.metal.clone(),
        Vec3::new(0., 0.52, 0.),
        Vec3::new(0.035, 0.58, 0.035),
        Quat::IDENTITY,
    );
    commands.entity(flag).add_children(&[arm, pole]);
    for row in 0..3 {
        for col in 0..4 {
            let tile = part(
                commands,
                art.cube.clone(),
                if (row + col) % 2 == 0 {
                    art.white.clone()
                } else {
                    dark.clone()
                },
                Vec3::new(0.07 + col as f32 * 0.115, 0.55 + row as f32 * 0.115, 0.),
                Vec3::new(0.115, 0.115, 0.014),
                Quat::IDENTITY,
            );
            commands.entity(flag).add_child(tile);
        }
    }
}

pub(crate) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &Track,
    art: &Art,
) {
    let interval = track.race_interval();
    let dark = materials.add(Color::srgb(0.026, 0.034, 0.044));
    let lines = if track.definition.closed {
        vec![(interval.start, "Start / finish", true, true)]
    } else {
        vec![
            (interval.start, "Start", true, false),
            (interval.finish, "Finish", false, true),
        ]
    };
    for (station, label, start, finish) in lines {
        let half = track.half_width(station);
        let center_lane = track.street_offset(0, station);
        let (origin, heading) = track.sample_route(0, station, center_lane);
        let tiles = ((half * 2.).round() as usize).max(2);
        for (parity, material) in [art.white.clone(), dark.clone()].into_iter().enumerate() {
            if !finish && parity == 1 {
                continue;
            }
            let mut points = Vec::new();
            let mut triangles = Vec::new();
            let first = if track.definition.closed {
                station - 0.72
            } else {
                (station - 0.72).min(track.length - 1.44)
            };
            for row in 0..2 {
                let behind = first + row as f32 * 0.72;
                for column in 0..tiles {
                    if finish && (row + column) % 2 != parity {
                        continue;
                    }
                    let lane = -half + 2. * half * column as f32 / tiles as f32;
                    let next_lane = lane + 2. * half / tiles as f32;
                    let idx = points.len() as u32;
                    let paint_depth = if finish { 0.72 } else { 0.17 };
                    for (s, l) in [
                        (behind, lane),
                        (behind + paint_depth, lane),
                        (behind + paint_depth, next_lane),
                        (behind, next_lane),
                    ] {
                        let (point, rotation) =
                            track.sample_route(0, s, l + track.street_offset(0, s));
                        points.push(point + rotation * Vec3::Y * 0.065 - origin);
                    }
                    triangles.extend([[idx, idx + 2, idx + 1], [idx, idx + 3, idx + 2]]);
                }
            }
            let a = points[triangles[0][0] as usize];
            let b = points[triangles[0][1] as usize];
            let c = points[triangles[0][2] as usize];
            if (b - a).cross(c - a).y < 0. {
                for tri in &mut triangles {
                    tri.swap(1, 2);
                }
            }
            commands.spawn((
                Name::new(format!("{label} painted timing line")),
                Mesh3d(meshes.add(crate::environment::mesh(&points, &triangles))),
                MeshMaterial3d(material),
                Transform::from_translation(origin),
                bevy::light::NotShadowCaster,
            ));
        }

        let anchor = |side: f32| {
            let edge = origin + heading * Vec3::X * side * (half + 1.4);
            edge.with_y(track.terrain_height(edge.x, edge.z).min(origin.y))
        };
        if start {
            starter(commands, materials, art, anchor(-1.), heading, &dark);
        }
        if finish {
            let banner = materials.add(Color::srgb(0.67, 0.10, 0.08));
            let height = origin.y + 5.65;
            let span = half * 2. + 2.8;
            let center = origin.with_y(height);
            let face = meshes.add(sign_face("FINISHED"));
            part(
                commands,
                art.cube.clone(),
                banner,
                center,
                Vec3::new(span, 0.9, 0.12),
                heading,
            );
            let width = (span * 0.50).min(6.);
            part(
                commands,
                face,
                art.white.clone(),
                center,
                Vec3::new(width, 3., 1.),
                heading,
            );
            for side in [-1., 1.] {
                let foot = anchor(side);
                let pole_height = height + 0.5 - foot.y;
                part(
                    commands,
                    art.cube.clone(),
                    art.metal.clone(),
                    foot + Vec3::Y * pole_height * 0.5,
                    Vec3::new(0.14, pole_height, 0.14),
                    heading,
                );
                for index in 0..4 {
                    for row in 0..2 {
                        let local = Vec3::new(
                            side * (span * 0.5 - 0.27 - index as f32 * 0.26),
                            0.13 - row as f32 * 0.26,
                            -0.071,
                        );
                        part(
                            commands,
                            art.cube.clone(),
                            if (index + row) % 2 == 0 {
                                art.white.clone()
                            } else {
                                dark.clone()
                            },
                            center + heading * local,
                            Vec3::new(0.26, 0.26, 0.02),
                            heading,
                        );
                    }
                }
            }
        }
    }
}
