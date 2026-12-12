from pathlib import Path
import shutil,sys
P=Path(__file__).resolve().parent;B=P.parent.parent;stem=sys.argv[1];f=B/(stem+'-native-v4-association')/'src/engine_pair_association.rs';dst=P/'preserved-pre-viewcap'/stem;dst.mkdir(parents=True,exist_ok=False);shutil.copy2(f,dst/f.name);s=f.read_text();s=s.replace('    owners: Vec<Entity>,','    owners: Vec<Entity>,\n    cameras:Vec<Entity>,',1);s=s.replace('    let mut frame = world.resource_mut::<Frame>();','    let cameras=world.query_filtered::<Entity,With<Camera>>().iter(world).collect::<Vec<_>>();\n    let mut frame = world.resource_mut::<Frame>();',1);s=s.replace('    frame.owners = owners;','    frame.owners = owners;\n    frame.cameras=cameras;',1)
marker='fn observe_render(world: &mut World) {'
helper='''type ViewCandidate=(Entity,bevy::render::view::RetainedViewEntity,Option<RenderVisibleEntities>);
fn camera_views(cameras:&[Entity],views:Vec<ViewCandidate>)->(Vec<ViewCandidate>,usize,usize) {
    let total=views.len();
    let mut matched=views.into_iter().filter(|v|cameras.contains(&v.1.main_entity.id())).collect::<Vec<_>>();
    matched.sort_by_key(|v|(v.1.main_entity.id().to_bits(),v.1.subview_index));
    let count=matched.len();matched.truncate(VIEW_CAP);(matched,count,total-count)
}
''';assert marker in s;s=s.replace(marker,helper+marker,1)
old='''    views.sort_by_key(|v| v.1.main_entity.id().to_bits());
    let count = views.len();
    views.truncate(VIEW_CAP);''';new='''    let all_view_count=views.len();
    let (views,count,non_camera_count)=camera_views(&frame.cameras,views);''';assert old in s;s=s.replace(old,new,1).replace('    let mut views = query\n','    let views = query\n',1)
s=s.replace('"view_count":count,"views_omitted":count.saturating_sub(VIEW_CAP),','"view_count":count,"all_render_view_count":all_view_count,"non_camera_view_count":non_camera_count,"non_camera_shadow_association":"UNKNOWN:not sampled","views_omitted":count.saturating_sub(VIEW_CAP),',1)
test='''
    #[test]
    fn actual_camera_ids_keep_light_subviews_from_consuming_camera_cap() {
        let(mut world,id,mesh)=fixture();let e=owner(&mut world,id,mesh,true);
        let lights=(0..VIEW_CAP+2).map(|_|world.spawn(DirectionalLight::default()).id()).collect::<Vec<_>>();
        let camera=view(&mut world,vec![e]);
        let cameras=world.query_filtered::<Entity,With<Camera>>().iter(&world).collect::<Vec<_>>();
        let all=lights.iter().copied().chain([camera]).map(|e|(e,bevy::render::view::RetainedViewEntity::new(e.into(),None,0),None)).collect();
        let(selected,count,non_camera)=camera_views(&cameras,all);assert_eq!(count,1);assert_eq!(non_camera,VIEW_CAP+2);assert_eq!(selected.len(),1);assert_eq!(selected[0].1.main_entity.id(),camera);
    }
''';idx=s.rfind('\n}');s=s[:idx]+test+s[idx:];f.write_text(s)
