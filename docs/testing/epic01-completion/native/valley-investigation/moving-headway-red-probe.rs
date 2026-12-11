use rr_core::traffic_avoidance::{Car,Memory,Request,local_flow_horizon};
fn main() {
 // Native tick1080 state; articulated bounds measured at first overlap tick1099.
 let rear=-13.429672f32;let front=3.5f32;
 let lead=Car {gap:4471.99365234375-4457.52294921875+(rear+front)*0.5,lane:-1.5,speed:17.733394622802734,lateral_speed:0.,lateral_goal:None,half_width:1.48,half_length:(front-rear)*0.5};
 let input=Request {lane:-1.2830199,speed:17.771713,desired:-1.2830199,cruise:30.,bounds:(-1.2830199,-1.2830199)};
 let plan=Memory::default().plan_local(input,&[lead],Some(local_flow_horizon(input.speed)),|_,_|true);
 println!("input={input:?} lead={lead:?} plan={plan:?}");
 assert!(plan.speed<lead.speed,"deficient moving headway must open separation, not merely match the leader");
}
