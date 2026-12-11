//! Synthetic deterministic geometry; executes the actual linked rr_core planner.
//! This is not a reconstruction or cause proof of a historical native stop.
use rr_core::escape::{self, observation, Memory};
use std::cell::Cell;
const START: [f32; 2] = [0., 0.];
const PREFERRED: [f32; 2] = [18., 0.];
const ALTERNATIVE: [f32; 2] = [0., 18.];
const WALLS: [[f32; 4]; 4] = [
    [14., -5., 15., 5.], [21., -5., 22., 5.],
    [14., -5., 22., -4.], [14., 4., 22., 5.],
];
// Exact closed rectangular solid/segment slab intersection, no clearance slop.
fn intersects(a: [f32; 2], b: [f32; 2], r: [f32; 4]) -> bool {
    let (mut lo, mut hi) = (0_f32, 1_f32);
    for axis in 0..2 {
        let d = b[axis] - a[axis];
        if d == 0. {
            if a[axis] < r[axis] || a[axis] > r[axis + 2] { return false; }
        } else {
            let t0 = (r[axis] - a[axis]) / d;
            let t1 = (r[axis + 2] - a[axis]) / d;
            lo = lo.max(t0.min(t1)); hi = hi.min(t0.max(t1));
            if lo > hi { return false; }
        }
    }
    true
}
fn clear(a: [f32; 2], b: [f32; 2]) -> bool {
    WALLS.iter().all(|r| !intersects(a, b, *r))
}
fn due_call(goals: [[f32; 2]; 3]) -> (Option<(bool, bool)>, usize, usize, observation::Trace) {
    let mut memory = Memory::default();
    // Ordinary 60 Hz calls reach the existing >3s wants_progress threshold.
    // No private state mutation or changed planner/expansion budget.
    let queries = Cell::new(0);
    let mut result = None;
    let mut budget_after = 1;
    observation::begin();
    for _ in 0..182 {
        let mut budget = 1;
        result = memory.tick_with_goals(1. / 60., START, 0., [0., 1.], || goals,
            true, &mut budget, |p| clear(p,p), |a,b| {
                queries.set(queries.get()+1); clear(a,b)
            });
        budget_after = budget;
        if budget == 0 { break; }
        // Avoid the observation cap during pre-threshold warmup.
        observation::finish(); observation::begin();
    }
    (result,budget_after,queries.get(),observation::finish().unwrap())
}
#[test]
fn free_preferred_endpoint_can_hide_reachable_alternative() {
    assert!(clear(PREFERRED,PREFERRED)); assert!(clear(ALTERNATIVE,ALTERNATIVE));
    assert!(!clear(START,PREFERRED)); assert!(clear(START,ALTERNATIVE));
    let route_queries = Cell::new(0);
    assert!(escape::route(START,PREFERRED,|a,b|{route_queries.set(route_queries.get()+1);clear(a,b)}).is_none());
    let alternative = escape::route(START,ALTERNATIVE,clear).expect("actual route reaches alternative");
    assert_eq!(alternative,vec![ALTERNATIVE]);
    let (result,budget,calls,trace)=due_call([PREFERRED,ALTERNATIVE,[0.,-18.]]);
    assert_eq!(result,None);assert_eq!(budget,0);assert_eq!(trace.omitted,0);
    let searches:Vec<_>=trace.events.iter().filter_map(|event|match event {
        observation::Event::Search {selected,state,budget_after,..}=>Some((*selected,state.path.clone(),*budget_after)),_=>None}).collect();
    assert_eq!(searches,vec![(Some(PREFERRED),vec![],0)]);
    println!("counterexample: selected={PREFERRED:?} empty route; alternative={alternative:?}; actual route callbacks={calls}; independent preferred callbacks={}",route_queries.get());
}
#[test]
fn reachable_preferred_is_preserved() {
    let (result,budget,_,trace)=due_call([ALTERNATIVE,PREFERRED,[0.,-18.]]);
    assert_eq!(result,Some((true,false))); assert_eq!(budget,0);
    assert!(trace.events.iter().any(|event|matches!(event,observation::Event::Search{selected:Some(p),..} if *p==ALTERNATIVE)));
}
#[test]
fn actual_geometry_blocks_wall_crossing_and_preserves_open_segment() {
    assert!(!clear([13.,0.],[16.,0.]));assert!(!clear([18.,3.],[18.,6.]));
    assert!(clear([16.,0.],[20.,0.]));assert!(clear(START,ALTERNATIVE));
}

#[test]
fn original_repeats_unreachable_preferred_across_real_retry_clock() {
    let mut memory=Memory::default(); let mut searches=Vec::new();
    for tick in 1..=600 {
        observation::begin(); let mut budget=1;
        let command=memory.tick_with_goals(1./60.,START,0.,[0.,1.],
            || [PREFERRED,ALTERNATIVE,[0.,-18.]],true,&mut budget,
            |p|clear(p,p),clear);
        let trace=observation::finish().unwrap(); assert_eq!(trace.omitted,0);
        for event in trace.events {
            if let observation::Event::Search{selected,state,budget_after,..}=event {
                assert_eq!(selected,Some(PREFERRED));assert!(state.path.is_empty());
                assert_eq!(budget_after,0);assert_eq!(command,None);searches.push(tick);
            }
        }
    }
    assert!(searches.len()>=3); assert!(searches.windows(2).all(|w|w[1]-w[0]>=120));
    assert!(escape::route(START,ALTERNATIVE,clear).is_some());
    println!("original repeated NONE at actual 60Hz ticks={searches:?}; same1attempt,2s retry and1024expansion limit");
}
