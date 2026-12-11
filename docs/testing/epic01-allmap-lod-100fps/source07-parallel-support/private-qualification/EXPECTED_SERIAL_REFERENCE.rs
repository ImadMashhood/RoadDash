/// Schedule in FixedUpdate after Gameplay and before PhysicsSet::SyncBackend.
/// This also runs for guests, whose race elapsed is supplied by host snapshots.
#[allow(clippy::too_many_arguments)]
fn serial_reference_update(
    mut commands: Commands,
    race: Res<Race>,
    track: Res<Track>,
    online: Option<Res<crate::online::Online>>,
    mut roots: Query<
        (Entity, &mut Mounted, &crate::npc::Npc, &mut Transform),
        Without<MountedLimb>,
    >,
    mut limbs: Query<(&MountedLimb, &mut Transform), Without<Mounted>>,
    mut support: Local<super::super::terrain_cache::RuntimeCache>,
    coverage: Option<Res<super::super::mounted_support::Coverage>>,
    mut invalid_support: Local<bool>,
) {
    if *invalid_support || coverage.as_ref().is_some_and(|coverage| !coverage.passed) {
        return;
    }
    // Track edits cannot make an immutable scene index valid on the following
    // tick merely because Changed<Track> clears. A new app owns a fresh latch.
    if track.is_changed()
        && let Some((_, mounted, _, _)) = roots
            .iter()
            .find(|(_, mounted, _, _)| !mounted.support.matches_track(&track))
    {
        *invalid_support = true;
        error!(
            "mounted support scene does not match changed Track for {}; support updates disabled",
            mounted.index
        );
        return;
    }
    // Network mounts retain the absolute replicated clock until their paused
    // path phase is part of the protocol. A local delay must not drift peers.
    let offline = online.as_ref().is_none_or(|online| online.lobby.is_none());
    let mut failed = [false; COUNT];
    support.sample(&track, track.is_changed(), || {
        for (entity, mut mounted, npc, mut transform) in &mut roots {
            let restarted = race.elapsed < mounted.last_elapsed;
            let resumed_online = !offline && mounted.phase_delay > 0.;
            if restarted || !offline {
                mounted.phase_delay = 0.;
            } else if !npc.active() {
                mounted.phase_delay += race.elapsed - mounted.last_elapsed;
            }
            mounted.last_elapsed = race.elapsed;
            if !npc.active() {
                continue;
            }
            let next = match pose_with_support(
                &track,
                mounted.index,
                race.elapsed - mounted.phase_delay,
                &mounted.support,
            ) {
                Ok(next) => next,
                Err(error) => {
                    failed[mounted.index] = true;
                    error!("mounted support failed for {}: {error:?}", mounted.index);
                    continue;
                }
            };
            if restarted || resumed_online {
                crate::environment::teleport_kinematic(&mut commands, entity, next);
            }
            *transform = next;
        }
    });
    let mut delays = [0.; COUNT];
    for (_, mounted, _, _) in &roots {
        delays[mounted.index] = mounted.phase_delay;
    }
    for (limb, mut transform) in &mut limbs {
        if failed[limb.index] {
            continue;
        }
        let (upper, lower) = leg_bind(limb.index, limb.leg, race.elapsed - delays[limb.index]);
        transform.rotation = if limb.lower {
            lower.rotation
        } else {
            upper.rotation
        };
    }
}
