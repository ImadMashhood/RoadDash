#[derive(Clone, Copy)]
struct ContactBudget {
    prediction: f32,
    own_skin: f32,
    other_max_skin: f32,
}
impl ContactBudget {
    fn broad(self) -> f32 {
        self.prediction + self.own_skin + self.other_max_skin
    }
}
#[derive(Clone, Copy)]
struct GlobalContactParameters {
    prediction: f32,
    other_max_skin: f32,
}
impl GlobalContactParameters {
    fn actual(ctx: &RapierContext<'_>) -> Option<Self> {
        let prediction = ctx.simulation.integration_parameters.prediction_distance();
        if !prediction.is_finite() || prediction < 0. {
            return None;
        }
        let mut other_max_skin = 0f32;
        for (_, other) in ctx.colliders.colliders.iter() {
            if !other.is_enabled() || other.is_sensor() {
                continue;
            }
            let skin = other.contact_skin();
            if !skin.is_finite() || skin < 0. {
                return None;
            }
            other_max_skin = other_max_skin.max(skin);
        }
        Some(Self { prediction, other_max_skin })
    }
}
#[derive(Clone, Copy, Default)]
enum ParameterRead {
    #[default]
    Unread,
    Invalid,
    Ready(GlobalContactParameters),
}
/// One immutable physics-context parameter snapshot per drive-system call.
/// Construct locally for that call; never retain across ticks or contexts.
#[derive(Default)]
pub(super) struct ContactParameters {
    state: ParameterRead,
    #[cfg(test)]
    scans: usize,
}
impl ContactParameters {
    fn for_owner(
        &mut self,
        ctx: &RapierContext<'_>,
        ego: &bevy_rapier3d::rapier::geometry::Collider,
    ) -> Option<ContactBudget> {
        let own_skin = ego.contact_skin();
        if !own_skin.is_finite() || own_skin < 0. {
            return None;
        }
        if matches!(self.state, ParameterRead::Unread) {
            #[cfg(test)]
            { self.scans += 1; }
            self.state = match GlobalContactParameters::actual(ctx) {
                Some(global) => ParameterRead::Ready(global),
                None => ParameterRead::Invalid,
            };
        }
        let ParameterRead::Ready(global) = self.state else {
            return None;
        };
        let budget = ContactBudget {
            prediction: global.prediction,
            own_skin,
            other_max_skin: global.other_max_skin,
        };
        // Keep the original per-owner arithmetic order and overflow rejection.
        budget.broad().is_finite().then_some(budget)
    }
}
