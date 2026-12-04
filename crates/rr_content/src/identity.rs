//! Validated identity namespaces for the live catalog and selected simulation.
//! This metadata does not choose tuning, cosmetics, race slots or network authority.
use crate::{
    Catalog,
    handling::{Handling, HandlingCatalog},
    track::TrackDef,
    weapons::Weapons,
};
use rr_core::{ContentId, weapons::Weapon};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const IDENTITY_SCHEMA_VERSION: u32 = 1;
pub const POLICE_RIDER: &str = "rider-police";
pub const POLICE_SUIT: &str = "suit-police";
pub const SUITS: [&str; 15] = [
    "suit-player",
    "suit-mike",
    "suit-cydney",
    "suit-jim",
    "suit-pearl",
    "suit-jon",
    "suit-rhonda",
    "suit-bose",
    "suit-axle",
    "suit-eric",
    "suit-buzz",
    "suit-druid",
    "suit-hog",
    "suit-serge",
    "suit-slash",
];
pub const ADAPTERS: [&str; 2] = ["bike-dynamic-01", "bike-assisted-01"];
pub const RIGS: [&str; 2] = ["rider-velocity-muscles-01", "rider-eleven-body-01"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleAdapter {
    Dynamic,
    Assisted,
}
impl VehicleAdapter {
    pub fn id(self) -> &'static str {
        match self {
            Self::Dynamic => ADAPTERS[0],
            Self::Assisted => ADAPTERS[1],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiderRig {
    VelocityMuscles,
    ElevenBody,
}
impl RiderRig {
    pub fn id(self) -> &'static str {
        match self {
            Self::VelocityMuscles => RIGS[0],
            Self::ElevenBody => RIGS[1],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicsMode {
    pub adapter: VehicleAdapter,
    pub rig: RiderRig,
}

pub const HELMETS: [&str; 3] = ["helmet-classic", "helmet-apex", "helmet-rally"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhysicsIdentity {
    pub bike: ContentId,
    pub handling: ContentId,
    pub adapter: ContentId,
    pub rig: ContentId,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CosmeticIdentity {
    pub suit: ContentId,
    pub helmet: ContentId,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub schema_version: u32,
    pub rider: ContentId,
    pub physics: PhysicsIdentity,
    pub cosmetics: CosmeticIdentity,
    pub weapon: Option<ContentId>,
    pub track: ContentId,
}

/// Registered IDs come from parsed authoring and explicit built-in cosmetic
/// families, not enum ordinals or localized display names. The officer shares
/// the existing chassis definition; his uniform has its own cosmetic identity.
pub struct Registry {
    riders: HashMap<ContentId, ContentId>,
    handling: HashSet<ContentId>,
    tracks: HashSet<ContentId>,
    suits: HashSet<ContentId>,
    helmets: HashSet<ContentId>,
    weapons: HashSet<ContentId>,
}
fn id(text: &str) -> Result<ContentId, String> {
    text.to_owned().try_into()
}
impl Registry {
    pub fn from_sources(
        catalog: &Catalog,
        presets: &[Handling],
        tracks: &[&TrackDef],
        weapons: &Weapons,
    ) -> Result<Self, String> {
        catalog.validate()?;
        HandlingCatalog {
            schema_version: 1,
            player_nitro_enabled: false,
            presets: presets.to_vec(),
        }
        .validate()?;
        if tracks.is_empty() {
            return Err("identity registry needs an active authored track".into());
        }
        let mut track_ids = HashSet::new();
        for track in tracks {
            track.validate()?;
            if !track_ids.insert(track.id.clone()) {
                return Err("duplicate identity track ID".into());
            }
        }
        let mut riders: HashMap<_, _> = catalog
            .riders
            .iter()
            .map(|r| (r.id.clone(), r.bike_id.clone()))
            .collect();
        if riders
            .insert(id(POLICE_RIDER)?, catalog.bikes[0].id.clone())
            .is_some()
        {
            return Err("reserved police rider ID".into());
        }
        let mut weapon_ids = HashSet::new();
        for weapon in Weapon::ALL {
            // Cross-check the same authored family used by the live inventory.
            let ability = weapons.ability(weapon);
            if !ability.source_contact.is_finite() || ability.source_contact <= 0. {
                return Err("invalid authored weapon identity".into());
            }
            if !weapon_ids.insert(id(weapon.id())?) {
                return Err("duplicate weapon ID".into());
            }
        }
        Ok(Self {
            riders,
            handling: presets
                .iter()
                .map(|p| id(&p.id))
                .collect::<Result<_, _>>()?,
            tracks: track_ids,
            suits: SUITS
                .into_iter()
                .chain([POLICE_SUIT])
                .map(id)
                .collect::<Result<_, _>>()?,
            helmets: HELMETS.into_iter().map(id).collect::<Result<_, _>>()?,
            weapons: weapon_ids,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn resolve(
        &self,
        rider: &ContentId,
        handling: &str,
        suit: &str,
        helmet: &str,
        weapon: Option<Weapon>,
        track: &ContentId,
        mode: PhysicsMode,
    ) -> Result<Selection, String> {
        let bike = self.riders.get(rider).ok_or("unregistered rider ID")?;
        let selection = Selection {
            schema_version: IDENTITY_SCHEMA_VERSION,
            rider: rider.clone(),
            physics: PhysicsIdentity {
                bike: bike.clone(),
                handling: id(handling)?,
                adapter: id(mode.adapter.id())?,
                rig: id(mode.rig.id())?,
            },
            cosmetics: CosmeticIdentity {
                suit: id(suit)?,
                helmet: id(helmet)?,
            },
            weapon: weapon.map(|w| id(w.id())).transpose()?,
            track: track.clone(),
        };
        self.validate(&selection)?;
        Ok(selection)
    }
    pub fn validate(&self, selection: &Selection) -> Result<(), String> {
        if selection.schema_version != IDENTITY_SCHEMA_VERSION
            || self.riders.get(&selection.rider) != Some(&selection.physics.bike)
            || !self.handling.contains(&selection.physics.handling)
            || !ADAPTERS.contains(&selection.physics.adapter.as_str())
            || !RIGS.contains(&selection.physics.rig.as_str())
            || !self.tracks.contains(&selection.track)
            || !self.suits.contains(&selection.cosmetics.suit)
            || !self.helmets.contains(&selection.cosmetics.helmet)
            || selection
                .weapon
                .as_ref()
                .is_some_and(|w| !self.weapons.contains(w))
        {
            return Err("unregistered or mismatched content identity".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sources() -> (Catalog, HandlingCatalog, TrackDef, Weapons) {
        (
            Catalog::builtin(),
            HandlingCatalog::from_json(include_str!("../../../content/handling.json")).unwrap(),
            TrackDef::from_json(include_str!("../../../content/tracks/handling.json")).unwrap(),
            Weapons::builtin(),
        )
    }
    #[test]
    fn all_authored_families_resolve_without_using_display_names_or_enum_serialization() {
        let (catalog, handling, track, weapons) = sources();
        let registry =
            Registry::from_sources(&catalog, &handling.presets, &[&track], &weapons).unwrap();
        for rider in &catalog.riders {
            for preset in &handling.presets {
                for weapon in Weapon::ALL {
                    let selection = registry
                        .resolve(
                            &rider.id,
                            &preset.id,
                            SUITS[rider.palette_index],
                            HELMETS[0],
                            Some(weapon),
                            &track.id,
                            PhysicsMode {
                                adapter: VehicleAdapter::Dynamic,
                                rig: RiderRig::VelocityMuscles,
                            },
                        )
                        .unwrap();
                    registry.validate(&selection).unwrap();
                    assert_eq!(selection.physics.bike, rider.bike_id);
                    assert_eq!(selection.weapon.unwrap().as_str(), weapon.id());
                }
            }
        }
    }
    #[test]
    fn cosmetics_cannot_change_physics_and_mismatched_namespace_or_schema_is_rejected() {
        let (catalog, handling, track, weapons) = sources();
        let registry =
            Registry::from_sources(&catalog, &handling.presets, &[&track], &weapons).unwrap();
        let original = registry
            .resolve(
                &catalog.riders[0].id,
                &handling.presets[1].id,
                SUITS[0],
                HELMETS[0],
                None,
                &track.id,
                PhysicsMode {
                    adapter: VehicleAdapter::Dynamic,
                    rig: RiderRig::VelocityMuscles,
                },
            )
            .unwrap();
        let changed = registry
            .resolve(
                &catalog.riders[0].id,
                &handling.presets[1].id,
                SUITS[8],
                HELMETS[2],
                None,
                &track.id,
                PhysicsMode {
                    adapter: VehicleAdapter::Dynamic,
                    rig: RiderRig::VelocityMuscles,
                },
            )
            .unwrap();
        assert_eq!(original.physics, changed.physics);
        assert_ne!(original.cosmetics, changed.cosmetics);
        for field in 0..5 {
            let mut invalid = original.clone();
            match field {
                0 => invalid.schema_version = 99,
                1 => invalid.physics.handling = original.cosmetics.suit.clone(),
                2 => invalid.physics.bike = "missing-bike".to_owned().try_into().unwrap(),
                3 => invalid.track = "missing-track".to_owned().try_into().unwrap(),
                _ => invalid.weapon = Some("missing-weapon".to_owned().try_into().unwrap()),
            }
            assert!(registry.validate(&invalid).is_err());
        }
        let encoded = serde_json::to_string(&changed).unwrap();
        let decoded: Selection = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, changed);
    }
}
