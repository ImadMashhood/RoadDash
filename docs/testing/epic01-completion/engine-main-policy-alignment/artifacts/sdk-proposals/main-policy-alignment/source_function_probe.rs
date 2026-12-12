#[path = "band_certificate.rs"]
mod band_certificate;
use band_certificate::Input;
use bevy_rapier3d::rapier::math::Rotation;
use serde_json::json;
fn main() {
    let mut results = Vec::new();
    let i = Input {
        c1: [
            f32::from_bits(3190679423),
            f32::from_bits(1036051489),
            f32::from_bits(1112418570),
        ],
        c2: [
            f32::from_bits(3190674836),
            f32::from_bits(1033462984),
            f32::from_bits(1112493251),
        ],
        q1: [
            f32::from_bits(1035226301),
            f32::from_bits(979301087),
            f32::from_bits(943327289),
            f32::from_bits(1065288068),
        ],
        q2: [
            f32::from_bits(1024974891),
            f32::from_bits(980823954),
            f32::from_bits(978731954),
            f32::from_bits(1065341666),
        ],
        moving_half: [
            f32::from_bits(1036831949),
            f32::from_bits(1031127695),
            f32::from_bits(1042536202),
        ],
        fixed_center: [
            f32::from_bits(0),
            f32::from_bits(3204448256),
            f32::from_bits(0),
        ],
        fixed_half: [
            f32::from_bits(1140457472),
            f32::from_bits(1056964608),
            f32::from_bits(1140457472),
        ],
        incoming_fraction: f32::from_bits(1065353216),
    };
    let q1 = Rotation::from_array(i.q1);
    let q2 = Rotation::from_array(i.q2);
    results.push(json!({"pair_id":2769,"update":45,"q1_normalized":q1.is_normalized(),"q2_normalized":q2.is_normalized(),"unchanged_main_certify_result":band_certificate::certify(i),"scope":"source-extracted pure function only; runtime binding guards not called"}));
    let i = Input {
        c1: [
            f32::from_bits(1043210495),
            f32::from_bits(1036158917),
            f32::from_bits(1112419123),
        ],
        c2: [
            f32::from_bits(1043214082),
            f32::from_bits(1033368224),
            f32::from_bits(1112493842),
        ],
        q1: [
            f32::from_bits(1034259499),
            f32::from_bits(979708151),
            f32::from_bits(935327170),
            f32::from_bits(1065298309),
        ],
        q2: [
            f32::from_bits(1025317224),
            f32::from_bits(979959253),
            f32::from_bits(976801319),
            f32::from_bits(1065340860),
        ],
        moving_half: [
            f32::from_bits(1036831949),
            f32::from_bits(1031127695),
            f32::from_bits(1042536202),
        ],
        fixed_center: [
            f32::from_bits(0),
            f32::from_bits(3204448256),
            f32::from_bits(0),
        ],
        fixed_half: [
            f32::from_bits(1140457472),
            f32::from_bits(1056964608),
            f32::from_bits(1140457472),
        ],
        incoming_fraction: f32::from_bits(1065353216),
    };
    let q1 = Rotation::from_array(i.q1);
    let q2 = Rotation::from_array(i.q2);
    results.push(json!({"pair_id":2771,"update":45,"q1_normalized":q1.is_normalized(),"q2_normalized":q2.is_normalized(),"unchanged_main_certify_result":band_certificate::certify(i),"scope":"source-extracted pure function only; runtime binding guards not called"}));
    let i = Input {
        c1: [
            f32::from_bits(1043792167),
            f32::from_bits(1043709039),
            f32::from_bits(1117216777),
        ],
        c2: [
            f32::from_bits(1043386591),
            f32::from_bits(1042977487),
            f32::from_bits(1117252829),
        ],
        q1: [
            f32::from_bits(1060164303),
            f32::from_bits(1019491734),
            f32::from_bits(1024714301),
            f32::from_bits(1060686234),
        ],
        q2: [
            f32::from_bits(1059675631),
            f32::from_bits(3148605511),
            f32::from_bits(997273440),
            f32::from_bits(1061156207),
        ],
        moving_half: [
            f32::from_bits(1036831949),
            f32::from_bits(1031127695),
            f32::from_bits(1042536202),
        ],
        fixed_center: [
            f32::from_bits(0),
            f32::from_bits(3204448256),
            f32::from_bits(0),
        ],
        fixed_half: [
            f32::from_bits(1140457472),
            f32::from_bits(1056964608),
            f32::from_bits(1140457472),
        ],
        incoming_fraction: f32::from_bits(1065353216),
    };
    let q1 = Rotation::from_array(i.q1);
    let q2 = Rotation::from_array(i.q2);
    results.push(json!({"pair_id":4313,"update":68,"q1_normalized":q1.is_normalized(),"q2_normalized":q2.is_normalized(),"unchanged_main_certify_result":band_certificate::certify(i),"scope":"source-extracted pure function only; runtime binding guards not called"}));
    let output = std::env::args().nth(1).unwrap();
    std::fs::write(output,serde_json::to_string_pretty(&json!({"rotation_type":core::any::type_name::<Rotation>(),"rotation_alignment":core::mem::align_of::<Rotation>(),"build_cfg_sse2":cfg!(target_feature="sse2"),"build_cfg_fma":cfg!(target_feature="fma"),"results":results})).unwrap()).unwrap();
}
