use bevy::prelude::*;
use rr_content::Catalog;
#[derive(Resource)]
pub struct GameContent(pub Catalog);
impl Default for GameContent {
    fn default() -> Self {
        Self(Catalog::builtin())
    }
}
#[derive(Component)]
pub struct ContentIdentity {
    pub rider: rr_core::ContentId,
    pub bike: rr_core::ContentId,
}
pub struct RoadContentPlugin;
impl Plugin for RoadContentPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameContent>()
            .init_resource::<IdentityCache>()
            .add_systems(
                Startup,
                validate_sources.before(crate::runtime::StartupSet::World),
            )
            .add_systems(
                FixedPreUpdate,
                synchronize
                    .before(crate::vehicle::attach)
                    .run_if(crate::online::simulates),
            )
            .add_systems(
                FixedUpdate,
                synchronize
                    .after(bevy_rapier3d::prelude::PhysicsSet::Writeback)
                    .before(crate::vehicle::telemetry)
                    .run_if(crate::online::simulates),
            );
    }
}

/// Validated active selection. Legacy `ContentIdentity` remains compatible;
/// this component separates the live physics and presentation namespaces.
#[derive(Component)]
pub struct ResolvedIdentity {
    pub selection: rr_content::identity::Selection,
    key: BindingKey,
}
#[derive(Clone, Copy, PartialEq)]
struct BindingKey {
    revision: u64,
    roster: usize,
    palette: usize,
    preset: usize,
    weapon: Option<rr_core::weapons::Weapon>,
    helmet: crate::models::gear::Helmet,
    police: bool,
    mode: rr_content::identity::PhysicsMode,
}
#[derive(Resource, Default)]
struct IdentityCache {
    registry: Option<rr_content::identity::Registry>,
    revision: u64,
}
fn validate_sources(
    content: Res<GameContent>,
    tuning: Option<Res<crate::vehicle::Tuning>>,
    track: Option<Res<crate::track::Track>>,
    mut cache: ResMut<IdentityCache>,
) {
    let (Some(tuning), Some(track)) = (tuning, track) else {
        return;
    };
    cache.registry = Some(
        rr_content::identity::Registry::from_sources(
            &content.0,
            &tuning.presets,
            &[&track.definition],
            &rr_content::weapons::Weapons::builtin(),
        )
        .expect("validated live identity sources"),
    );
    cache.revision += 1;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn synchronize(
    mut commands: Commands,
    content: Res<GameContent>,
    tuning: Option<Res<crate::vehicle::Tuning>>,
    track: Option<Res<crate::track::Track>>,
    preferences: Option<Res<crate::settings::Preferences>>,
    adapter: Option<Res<crate::vehicle::VehiclePhysicsAdapter>>,
    anatomy: Option<Res<crate::biomechanics::Settings>>,
    network: Option<Res<crate::online::NetState>>,
    online: Option<Res<crate::online::Online>>,
    race: Option<Res<crate::game::Race>>,
    mut cache: ResMut<IdentityCache>,
    riders: Query<(Entity, &crate::game::Rider, Option<&ResolvedIdentity>)>,
) {
    use rr_content::identity::{PhysicsMode, RiderRig, VehicleAdapter};
    let (Some(tuning), Some(track)) = (tuning, track) else {
        return;
    };
    if cache.registry.is_none() || content.is_changed() || tuning.is_changed() || track.is_changed()
    {
        cache.registry = Some(
            rr_content::identity::Registry::from_sources(
                &content.0,
                &tuning.presets,
                &[&track.definition],
                &rr_content::weapons::Weapons::builtin(),
            )
            .expect("validated selected identity sources"),
        );
        cache.revision += 1;
    }
    let Some(registry) = &cache.registry else {
        return;
    };
    let selected = preferences
        .as_ref()
        .map_or_else(Default::default, |p| p.file.gear);
    let local_slot = network.as_ref().map_or(0, |n| n.local_slot);
    let preview = race
        .as_ref()
        .is_none_or(|r| r.phase == crate::game::Phase::Garage)
        || online.as_ref().is_some_and(|o| o.lobby.is_some());
    let mode = PhysicsMode {
        adapter: if adapter
            .as_ref()
            .is_some_and(|a| **a == crate::vehicle::VehiclePhysicsAdapter::Dynamic)
        {
            VehicleAdapter::Dynamic
        } else {
            VehicleAdapter::Assisted
        },
        rig: if anatomy.as_ref().is_some_and(|a| a.enabled) {
            RiderRig::VelocityMuscles
        } else {
            RiderRig::ElevenBody
        },
    };
    for (entity, rider, identity) in &riders {
        let (palette, helmet) = crate::models::gear::selected_appearance(
            rider.palette_index,
            rider.id == local_slot && !rider.police,
            preview,
            selected,
        );
        let key = BindingKey {
            revision: cache.revision,
            roster: rider.roster_slot,
            palette,
            preset: tuning.selected,
            weapon: rider.weapon,
            helmet,
            police: rider.police,
            mode,
        };
        if identity.is_some_and(|i| i.key == key) {
            continue;
        }
        let rider_id = if rider.police {
            rr_content::identity::POLICE_RIDER
                .to_owned()
                .try_into()
                .expect("stable police ID")
        } else {
            let Some(character) = content.0.riders.get(rider.roster_slot) else {
                commands.entity(entity).remove::<ResolvedIdentity>();
                continue;
            };
            // The current shared drive adapter selects catalog bike zero. Do not
            // claim a different authored bike is physically active when it is not.
            assert_eq!(
                character.bike_id, content.0.bikes[0].id,
                "per-rider bike binding is not supported by the current drive adapter"
            );
            character.id.clone()
        };
        let suit = if palette == crate::models::OFFICER_PALETTE {
            rr_content::identity::POLICE_SUIT
        } else {
            // Legacy actor palette indices wrap exactly like shirt_color and
            // model material selection; only the officer sentinel is special.
            crate::models::gear::Suit::ALL[palette % crate::models::gear::Suit::ALL.len()].id()
        };
        let Some(preset) = tuning.presets.get(tuning.selected) else {
            panic!("unregistered handling selection");
        };
        let selection = registry
            .resolve(
                &rider_id,
                &preset.id,
                suit,
                helmet.id(),
                rider.weapon,
                &track.definition.id,
                mode,
            )
            .expect("validated active content identity");
        commands
            .entity(entity)
            .insert(ResolvedIdentity { selection, key });
    }
}

#[cfg(test)]
mod identity_tests {
    use super::*;
    use crate::{
        game::{Phase, Race, Rider},
        models::gear::{Gear, Helmet, Suit},
        vehicle::{BikeState, Tuning, VehiclePhysicsAdapter, VehicleTelemetry},
    };
    use bevy::ecs::system::RunSystemOnce;

    fn fixture() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(RoadContentPlugin)
            .init_resource::<Tuning>()
            .init_resource::<crate::track::Track>()
            .init_resource::<crate::settings::Preferences>()
            .init_resource::<crate::biomechanics::Settings>()
            .insert_resource(VehiclePhysicsAdapter::Dynamic)
            .insert_resource(Race {
                phase: Phase::Garage,
                ..default()
            })
            .init_resource::<VehicleTelemetry>()
            .init_resource::<Time<Fixed>>();
        let rider = app
            .world_mut()
            .spawn((
                Rider::new(0),
                Transform::from_xyz(2., 3., 4.),
                BikeState::default(),
            ))
            .id();
        (app, rider)
    }
    fn synchronize_frame(app: &mut App) {
        app.world_mut().run_schedule(FixedPreUpdate);
    }
    #[test]
    fn officer_cosmetics_do_not_require_or_grant_police_behavior() {
        let (mut app, owner) = fixture();
        synchronize_frame(&mut app);
        let original = app
            .world()
            .get::<ResolvedIdentity>(owner)
            .unwrap()
            .selection
            .clone();
        app.world_mut()
            .get_mut::<Rider>(owner)
            .unwrap()
            .palette_index = crate::models::OFFICER_PALETTE;
        synchronize_frame(&mut app);
        let uniform = &app
            .world()
            .get::<ResolvedIdentity>(owner)
            .unwrap()
            .selection;
        assert_eq!(uniform.rider, original.rider);
        assert_eq!(uniform.physics, original.physics);
        assert_eq!(
            uniform.cosmetics.suit.as_str(),
            rr_content::identity::POLICE_SUIT
        );
        assert!(!app.world().get::<Rider>(owner).unwrap().police);
    }

    #[test]
    fn legacy_officer_slot_palette_matches_the_rendered_wrapped_suit() {
        let (mut app, owner) = fixture();
        *app.world_mut().get_mut::<Rider>(owner).unwrap() = Rider::new(crate::police::OFFICER_ID);
        synchronize_frame(&mut app);
        let selected = &app
            .world()
            .get::<ResolvedIdentity>(owner)
            .unwrap()
            .selection;
        assert_eq!(selected.rider.as_str(), rr_content::identity::POLICE_RIDER);
        assert_eq!(selected.cosmetics.suit.as_str(), Suit::Player.id());
        assert!(app.world().get::<Rider>(owner).unwrap().police);
    }
    #[test]
    fn active_binding_tracks_roster_cosmetics_and_modes_without_mutating_the_actor() {
        let (mut app, owner) = fixture();
        app.world_mut().get_mut::<Rider>(owner).unwrap().roster_slot = 8;
        app.world_mut()
            .get_mut::<Rider>(owner)
            .unwrap()
            .palette_index = 8;
        synchronize_frame(&mut app);
        let first = app
            .world()
            .get::<ResolvedIdentity>(owner)
            .unwrap()
            .selection
            .clone();
        assert_eq!(first.rider.as_str(), "rider-axle");
        assert_eq!(first.physics.adapter.as_str(), "bike-dynamic-01");
        assert_eq!(first.physics.rig.as_str(), "rider-eleven-body-01");
        let original_pose = *app.world().get::<Transform>(owner).unwrap();
        app.world_mut()
            .resource_mut::<crate::settings::Preferences>()
            .file
            .gear = Gear {
            suit: Suit::Mike,
            helmet: Helmet::Rally,
        };
        synchronize_frame(&mut app);
        let dressed = app
            .world()
            .get::<ResolvedIdentity>(owner)
            .unwrap()
            .selection
            .clone();
        assert_eq!(dressed.rider, first.rider);
        assert_eq!(dressed.physics, first.physics);
        assert_eq!(dressed.cosmetics.suit.as_str(), "suit-mike");
        assert_eq!(dressed.cosmetics.helmet.as_str(), "helmet-rally");
        assert_eq!(*app.world().get::<Transform>(owner).unwrap(), original_pose);
        assert_eq!(
            app.world().get::<BikeState>(owner).unwrap().velocity,
            Vec3::ZERO
        );

        *app.world_mut().resource_mut::<VehiclePhysicsAdapter>() = VehiclePhysicsAdapter::Assisted;
        app.world_mut()
            .resource_mut::<crate::biomechanics::Settings>()
            .enabled = true;
        app.world_mut().resource_mut::<Tuning>().selected = 0;
        app.world_mut().get_mut::<Rider>(owner).unwrap().weapon =
            Some(rr_core::weapons::Weapon::Chain);
        app.world_mut()
            .resource_mut::<crate::track::Track>()
            .definition
            .id = "authored-test-track".to_owned().try_into().unwrap();
        synchronize_frame(&mut app);
        let changed = &app
            .world()
            .get::<ResolvedIdentity>(owner)
            .unwrap()
            .selection;
        assert_eq!(changed.physics.adapter.as_str(), "bike-assisted-01");
        assert_eq!(changed.physics.rig.as_str(), "rider-velocity-muscles-01");
        assert_eq!(changed.physics.handling.as_str(), "light-agile");
        assert_eq!(changed.weapon.as_ref().unwrap().as_str(), "chain");
        assert_eq!(changed.track.as_str(), "authored-test-track");
        assert_ne!(changed.physics, first.physics);
        assert_eq!(*app.world().get::<Transform>(owner).unwrap(), original_pose);
    }
    #[test]
    fn real_vehicle_telemetry_uses_stable_ids_and_retains_legacy_slot_fields() {
        let (mut app, owner) = fixture();
        app.world_mut().get_mut::<Rider>(owner).unwrap().weapon =
            Some(rr_core::weapons::Weapon::Club);
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        synchronize_frame(&mut app);
        app.world_mut()
            .run_system_once(crate::vehicle::telemetry)
            .unwrap();
        let log = app.world().resource::<VehicleTelemetry>();
        let sample = log.samples.back().unwrap();
        assert_eq!(sample["rider_id"], 0);
        assert_eq!(sample["racer_slot"], 0);
        assert_eq!(sample["stable_rider_id"], "rider-you");
        assert_eq!(sample["weapon_id"], "club");
        assert_eq!(sample["physics_adapter_id"], "bike-dynamic-01");
        assert_eq!(sample["rider_rig_id"], "rider-eleven-body-01");
        assert_eq!(
            sample["track_id"],
            app.world()
                .resource::<crate::track::Track>()
                .definition
                .id
                .as_str()
        );
        assert_eq!(sample["protocol_schema_version"], rr_core::online::PROTOCOL);
        assert_eq!(
            sample["active_content"]["schema_version"],
            rr_content::identity::IDENTITY_SCHEMA_VERSION
        );
        // An actual catalog selection must win over the old telemetry fallback.
        {
            let mut content = app.world_mut().resource_mut::<GameContent>();
            let bike: rr_core::ContentId = "authored-bike-01".to_owned().try_into().unwrap();
            content.0.bikes[0].id = bike.clone();
            for rider in &mut content.0.riders {
                rider.bike_id = bike.clone();
            }
        }
        synchronize_frame(&mut app);
        app.world_mut()
            .run_system_once(crate::vehicle::telemetry)
            .unwrap();
        let sample = app
            .world()
            .resource::<VehicleTelemetry>()
            .samples
            .back()
            .unwrap();
        assert_eq!(sample["bike_id"], "authored-bike-01");
        assert_eq!(
            sample["active_content"]["physics"]["bike"],
            "authored-bike-01"
        );
    }
    #[test]
    fn a_same_tick_inventory_change_is_resolved_before_telemetry() {
        let (mut app, _) = fixture();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        synchronize_frame(&mut app);
        app.add_systems(
            FixedUpdate,
            (
                (|mut riders: Query<&mut Rider>| {
                    for mut rider in &mut riders {
                        rider.weapon = Some(rr_core::weapons::Weapon::Whip);
                    }
                })
                .before(synchronize),
                crate::vehicle::telemetry.after(synchronize),
            ),
        );
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(
            app.world()
                .resource::<VehicleTelemetry>()
                .samples
                .back()
                .unwrap()["weapon_id"],
            "whip"
        );
    }
    #[test]
    fn old_cosmetic_aliases_keep_their_original_meanings_and_wire_version() {
        for (alias, expected) in [
            ("classic", Suit::Player),
            ("ember", Suit::Mike),
            ("glacier", Suit::Axle),
        ] {
            let gear: Gear = serde_json::from_value(serde_json::json!({"suit":alias})).unwrap();
            assert_eq!(gear.suit, expected);
            assert_eq!(gear.suit.id(), expected.id());
            assert_eq!(gear.helmet, Helmet::Classic);
        }
        assert_eq!(
            serde_json::to_string(&rr_core::weapons::Weapon::Club).unwrap(),
            "\"Club\""
        );
        assert_eq!(rr_core::PROTOCOL_SCHEMA_VERSION, rr_core::online::PROTOCOL);
        // ADR271 deliberately versions the explicit retired-NPC wire state.
        // Cosmetic aliases and persistent save/content schemas remain stable.
        assert_eq!(rr_core::online::PROTOCOL, 5);
        assert!(!rr_core::online::compatible_protocol(4));
        assert_eq!(rr_core::SAVE_SCHEMA_VERSION, 1);
        assert_eq!(crate::content::GameContent::default().0.schema_version, 1);
    }
}
