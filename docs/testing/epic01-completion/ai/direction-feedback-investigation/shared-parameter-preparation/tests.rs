    use bevy_rapier3d::{
        plugin::context::{RapierContextColliders, RapierContextJoints, RapierContextSimulation, RapierRigidBodySet},
        rapier::geometry::{Collider as RawCollider, ColliderBuilder},
    };
    #[derive(Default)]
    struct ParameterWorld {
        simulation: RapierContextSimulation,
        colliders: RapierContextColliders,
        joints: RapierContextJoints,
        rigidbody_set: RapierRigidBodySet,
    }
    impl ParameterWorld {
        fn context(&self) -> RapierContext<'_> {
            RapierContext {
                simulation: &self.simulation,
                colliders: &self.colliders,
                joints: &self.joints,
                rigidbody_set: &self.rigidbody_set,
            }
        }
    }
    fn parameter_owner(skin: f32) -> RawCollider {
        ColliderBuilder::cuboid(0.36, 0.28, 1.05).contact_skin(skin).build()
    }
    #[test]
    fn actual_context_parameter_scan_is_lazy_and_shared_between_distinct_owners() {
        let mut world = ParameterWorld::default();
        let first = world.colliders.colliders.insert(parameter_owner(0.01));
        let second = world.colliders.colliders.insert(parameter_owner(0.03));
        world.colliders.colliders.insert(parameter_owner(0.13));
        world.colliders.colliders.insert(ColliderBuilder::ball(1.).sensor(true).contact_skin(f32::NAN).build());
        world.colliders.colliders.insert(ColliderBuilder::ball(1.).enabled(false).contact_skin(-1.).build());
        let ctx = world.context();
        let mut parameters = ContactParameters::default();
        assert_eq!(parameters.scans, 0);
        for (owner, skin) in [(first, 0.01), (second, 0.03), (first, 0.01)] {
            let budget = parameters.for_owner(&ctx, ctx.colliders.colliders.get(owner).unwrap()).unwrap();
            assert_eq!(budget.prediction, ctx.simulation.integration_parameters.prediction_distance());
            assert_eq!(budget.own_skin, skin);
            assert_eq!(budget.other_max_skin, 0.13);
            assert_eq!(budget.broad().to_bits(), (budget.prediction + skin + 0.13).to_bits());
            assert_eq!(parameters.scans, 1);
        }
    }
    #[test]
    fn empty_actual_context_has_zero_other_skin_and_owner_failures_do_not_poison_shared_data() {
        let world = ParameterWorld::default();
        let ctx = world.context();
        let mut parameters = ContactParameters::default();
        assert!(parameters.for_owner(&ctx, &parameter_owner(f32::NAN)).is_none());
        assert_eq!(parameters.scans, 0);
        for skin in [0., 0.4] {
            let budget = parameters.for_owner(&ctx, &parameter_owner(skin)).unwrap();
            assert_eq!(budget.own_skin, skin);
            assert_eq!(budget.other_max_skin, 0.);
            assert_eq!(parameters.scans, 1);
        }
        let mut overflow_world = ParameterWorld::default();
        overflow_world.simulation.integration_parameters.normalized_prediction_distance = f32::MAX;
        let mut overflow_parameters = ContactParameters::default();
        assert!(overflow_parameters.for_owner(&overflow_world.context(), &parameter_owner(f32::MAX)).is_none());
        let normal = overflow_parameters.for_owner(&overflow_world.context(), &parameter_owner(0.)).unwrap();
        assert_eq!(normal.prediction, f32::MAX);
        assert_eq!(normal.broad(), f32::MAX);
        assert_eq!(overflow_parameters.scans, 1);
    }
    #[test]
    fn invalid_actual_global_parameters_are_read_once_and_rejected_for_every_owner() {
        for (prediction, skin) in [(f32::NAN, 0.1), (-0.1, 0.1), (0.02, f32::NAN), (0.02, -0.1)] {
            let mut world = ParameterWorld::default();
            world.simulation.integration_parameters.normalized_prediction_distance = prediction;
            world.colliders.colliders.insert(parameter_owner(skin));
            let ctx = world.context();
            let mut parameters = ContactParameters::default();
            for owner_skin in [0., 0.03] {
                assert!(parameters.for_owner(&ctx, &parameter_owner(owner_skin)).is_none());
                assert_eq!(parameters.scans, 1);
            }
        }
    }
    #[test]
    fn a_new_drive_call_recomputes_actual_changed_and_previously_invalid_parameters() {
        let mut world = ParameterWorld::default();
        world.simulation.integration_parameters.normalized_prediction_distance = 0.02;
        let obstacle = world.colliders.colliders.insert(parameter_owner(0.04));
        let owner = parameter_owner(0.01);
        {
            let mut call = ContactParameters::default();
            let budget = call.for_owner(&world.context(), &owner).unwrap();
            assert_eq!((budget.prediction, budget.other_max_skin), (0.02, 0.04));
            assert_eq!(call.scans, 1);
        }
        world.colliders.colliders.get_mut(obstacle).unwrap().set_contact_skin(f32::NAN);
        {
            let mut call = ContactParameters::default();
            assert!(call.for_owner(&world.context(), &owner).is_none());
            assert_eq!(call.scans, 1);
        }
        world.colliders.colliders.get_mut(obstacle).unwrap().set_contact_skin(0.17);
        world.simulation.integration_parameters.normalized_prediction_distance = 0.07;
        {
            let mut call = ContactParameters::default();
            let budget = call.for_owner(&world.context(), &owner).unwrap();
            assert_eq!((budget.prediction, budget.other_max_skin), (0.07, 0.17));
            assert_eq!(call.scans, 1);
        }
    }
