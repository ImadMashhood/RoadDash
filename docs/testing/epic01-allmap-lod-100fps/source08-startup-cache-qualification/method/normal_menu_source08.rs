//! Read-only normal startup boundary witness. No smoke, driver, state/input/time/camera writes.
use bevy::prelude::*;
use road_dash::runtime::AppScreen;
use serde_json::json;
use std::{collections::VecDeque, time::Instant};
#[derive(Resource)]
struct Probe {
    start: Instant,
    frame: u64,
    history: VecDeque<serde_json::Value>,
    recorded: bool,
}
fn main() -> AppExit {
    assert_eq!(
        std::env::args().count(),
        1,
        "normal startup only: no driver flags"
    );
    assert_eq!(std::env::var("ROADDASH_TRACK").as_deref(), Ok("hills"));
    assert_eq!(std::env::var("ROADDASH_QUALITY").as_deref(), Ok("high"));
    assert_eq!(std::env::var("ROADDASH_LEGACY_PROPS").as_deref(), Ok("0"));
    let start = Instant::now();
    let mut app = road_dash::build_app(false);
    assert!(matches!(
        app.world().resource::<bevy::time::TimeUpdateStrategy>(),
        bevy::time::TimeUpdateStrategy::Automatic
    ));
    {
        let mut p = app
            .world_mut()
            .resource_mut::<road_dash::settings::Preferences>();
        p.read_only = true;
        p.path = None;
    }
    app.insert_resource(road_dash::game::Persistence(false));
    app.insert_resource(Probe {
        start,
        frame: 0,
        history: VecDeque::new(),
        recorded: false,
    });
    app.add_systems(Last, history_and_bound)
        .add_systems(OnEnter(AppScreen::MainMenu), menu_boundary);
    road_dash::run_app(app)
}
fn history_and_bound(
    mut p: ResMut<Probe>,
    screen: Res<State<AppScreen>>,
    meshes: Query<&Mesh3d>,
    mut exit: MessageWriter<AppExit>,
) {
    p.frame += 1;
    let row = json!({"frame":p.frame,"screen":format!("{:?}",screen.get()),"mesh_entities":meshes.iter().count(),"wall_seconds":p.start.elapsed().as_secs_f64()});
    if p.history.len() == 8 {
        p.history.pop_front();
    }
    p.history.push_back(row);
    if !p.recorded && p.start.elapsed().as_secs_f64() >= 90. {
        let report = json!({"status":"FAIL_90S_NO_MAIN_MENU_BOUNDARY","screen":format!("{:?}",screen.get()),"prior_mesh_frames":p.history,"wall_seconds":p.start.elapsed().as_secs_f64()});
        write_receipt(&report);
        p.recorded = true;
        exit.write(AppExit::error());
    }
}
fn write_receipt(value: &serde_json::Value) {
    let path = std::path::PathBuf::from(
        std::env::var_os("ROADDASH_MENU_RECEIPT").expect("unique receipt required"),
    );
    assert!(!path.exists());
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn menu_boundary(
    mut p: ResMut<Probe>,
    screen: Res<State<AppScreen>>,
    (art, server, spawner, detail, tangent, hills, woodland, budget, preferences, persistence): (
        Res<road_dash::world::Art>,
        Res<AssetServer>,
        Res<bevy::world_serialization::WorldInstanceSpawner>,
        Res<road_dash::material_detail::Queue>,
        Res<road_dash::tangent_detail::Queue>,
        Option<Res<road_dash::world_gen::hills::Census>>,
        Option<Res<road_dash::world_gen::hills::woodland::WoodlandCensus>>,
        Res<road_dash::quality::Budget>,
        Res<road_dash::settings::Preferences>,
        Res<road_dash::game::Persistence>,
    ),
    roots: Query<(
        &WorldAssetRoot,
        Option<&bevy::world_serialization::WorldInstance>,
    )>,
    meshes: Query<&Mesh3d>,
    props: Query<&road_dash::props::PropVisual>,
    mut exit: MessageWriter<AppExit>,
) {
    assert_eq!(*screen.get(), AppScreen::MainMenu);
    assert!(!p.recorded, "first boundary only");
    let mut root_rows = Vec::new();
    let mut loaded = 0;
    let mut ready = 0;
    for (root, instance) in &roots {
        let dependencies = server.is_loaded_with_dependencies(root.id());
        let instance_ready = instance.is_some_and(|i| spawner.instance_is_ready(**i));
        loaded += usize::from(dependencies);
        ready += usize::from(instance_ready);
        root_rows.push(json!({"source":server.get_path(root.id()).map(|p|p.to_string()),"dependencies_loaded":dependencies,"instance_ready":instance_ready,"load_state":format!("{:?}",server.get_load_state(root.id()))}));
    }
    root_rows.sort_by_cached_key(|r| r.to_string());
    let catalog=art.props.as_ref().map(|a|json!({"server_present":a.server.is_some(),"schema":a.catalog.schema_version,"records":a.catalog.records.iter().map(|r|json!({"id":r.id,"builder":r.builder,"files":r.files,"skin_files":r.skin_files})).collect::<Vec<_>>()}));
    let mut owners: Vec<_> = props.iter().map(|v| (v.id.clone(), v.family)).collect();
    owners.sort();
    let manifest = std::path::Path::new("/home/imad/Documents/ChatGPT/RoadRash");
    let prop_root = manifest.join("art/props/mesh_assets");
    let missing: Vec<_> = art
        .props
        .as_ref()
        .into_iter()
        .flat_map(|a| a.catalog.records.iter())
        .flat_map(|r| r.files.iter().chain(&r.skin_files))
        .filter(|f| !prop_root.join(f).is_file())
        .cloned()
        .collect();
    let all_ready = !root_rows.is_empty()
        && loaded == root_rows.len()
        && ready == root_rows.len()
        && detail.settled()
        && tangent.settled()
        && art
            .props
            .as_ref()
            .is_some_and(|a| a.server.is_some() && !a.catalog.records.is_empty())
        && art.models.is_some()
        && missing.is_empty()
        && hills.is_some()
        && woodland.is_some()
        && meshes.iter().count() > 0;
    let report = json!({"status":if all_ready{"PASS_FIRST_ACTUAL_MAIN_MENU_READY"}else{"FAIL_FIRST_ACTUAL_MAIN_MENU_NOT_READY"},"normal_build_app_smoke":false,"time_strategy":"Automatic unchanged","first_actual_screen":"MainMenu","wall_seconds":p.start.elapsed().as_secs_f64(),"frame":p.frame,"prior_mesh_frames":p.history,"prior_frame_count":p.history.len(),"mesh_entities_at_boundary":meshes.iter().count(),"roots_total":root_rows.len(),"roots_dependencies_loaded":loaded,"roots_instances_ready":ready,"root_sources":root_rows,"material_queue_ready":detail.settled(),"tangent_queue_ready":tangent.settled(),"authored_models_present":art.models.is_some(),"catalog":catalog,"prop_source_owners":owners,"missing_prop_files":missing,"hills_census":hills.as_deref(),"woodland_census":woodland.as_deref(),"quality":&*budget,"actual_asset_directory":road_dash::models::asset_directory(),"prop_source_directory":prop_root.canonicalize().ok(),"architecture_source_directory":manifest.join("art/buildings/mesh_assets").canonicalize().ok(),"preferences_read_only":preferences.read_only,"preferences_path_none":preferences.path.is_none(),"persistence":persistence.0,"limits":"literal normal-menu CPU readiness and mesh census, not GPU draw completion/FPS/hardware proof; no phase/input/camera/time mutation"});
    write_receipt(&report);
    p.recorded = true;
    exit.write(if all_ready {
        AppExit::Success
    } else {
        AppExit::error()
    });
}
