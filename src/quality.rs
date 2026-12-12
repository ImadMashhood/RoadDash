//! Reproducible presentation budgets; no simulation, collider or content admission.
use bevy::{light::DirectionalLightShadowMap, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    Low,
    Medium,
    #[default]
    High,
}

impl Preset {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            _ => Err(format!(
                "unknown quality preset {value:?}; expected low, medium or high"
            )),
        }
    }

    pub fn budget(self) -> Budget {
        match self {
            Self::Low => Budget {
                preset: self,
                msaa_samples: 1,
                shadow_map_size: 512,
                shadow_distance_cap_m: Some(150.),
                cloud_steps: 0,
            },
            Self::Medium => Budget {
                preset: self,
                msaa_samples: 2,
                shadow_map_size: 1024,
                shadow_distance_cap_m: Some(300.),
                cloud_steps: 6,
            },
            Self::High => Budget {
                preset: self,
                msaa_samples: 4,
                shadow_map_size: 2048,
                shadow_distance_cap_m: None,
                cloud_steps: 12,
            },
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, serde::Serialize)]
pub struct Budget {
    pub preset: Preset,
    pub msaa_samples: u32,
    pub shadow_map_size: usize,
    pub shadow_distance_cap_m: Option<f32>,
    pub cloud_steps: u32,
}

pub fn selected() -> Preset {
    std::env::var("ROADDASH_QUALITY")
        .ok()
        .map_or(Preset::High, |value| {
            Preset::parse(&value).unwrap_or_else(|error| {
                warn!("{error}; retaining high quality");
                Preset::High
            })
        })
}

fn camera_added(add: On<Add<Camera3d>>, budget: Res<Budget>, mut commands: Commands) {
    commands
        .entity(add.entity)
        .insert(Msaa::from_samples(budget.msaa_samples));
}

pub fn install(app: &mut App) {
    let budget = selected().budget();
    println!(
        "Presentation quality: {}",
        serde_json::to_string(&budget).expect("finite presentation budget")
    );
    app.insert_resource(DirectionalLightShadowMap {
        size: budget.shadow_map_size,
    })
    .insert_resource(budget)
    .add_observer(camera_added);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_are_explicit_bounded_and_high_preserves_existing_render_defaults() {
        assert!(Preset::parse("automatic").is_err());
        let high = Preset::High.budget();
        assert_eq!(high.msaa_samples, Msaa::default().samples());
        assert_eq!(
            high.shadow_map_size,
            DirectionalLightShadowMap::default().size
        );
        assert_eq!(high.cloud_steps, crate::world_gen::hills::clouds::STEPS);
        assert!(high.shadow_distance_cap_m.is_none());
        for (name, samples) in [("low", 1), ("medium", 2), ("high", 4)] {
            let budget = Preset::parse(name).unwrap().budget();
            assert_eq!(budget.msaa_samples, samples);
            assert!(budget.shadow_map_size.is_power_of_two());
        }
    }

    #[test]
    fn late_cameras_receive_quality_without_touching_the_authoritative_body() {
        let mut app = App::new();
        app.insert_resource(Preset::Low.budget())
            .add_observer(camera_added);
        let body = app
            .world_mut()
            .spawn((
                bevy_rapier3d::prelude::RigidBody::Dynamic,
                bevy_rapier3d::prelude::Collider::ball(0.5),
                Transform::from_xyz(3., 4., 5.),
            ))
            .id();
        for _ in 0..2 {
            let camera = app.world_mut().spawn(Camera3d::default()).id();
            app.world_mut().flush();
            assert_eq!(app.world().get::<Msaa>(camera), Some(&Msaa::Off));
            assert_eq!(
                app.world().get::<Transform>(body).unwrap().translation,
                Vec3::new(3., 4., 5.)
            );
            assert!(
                app.world()
                    .get::<bevy_rapier3d::prelude::Collider>(body)
                    .is_some()
            );
        }
    }
}
