use rr_core::escape::Memory;
use std::cell::RefCell;
const START:[f32;2]=[0.,0.];
const PREFERRED:[f32;2]=[18.,0.];
const WALLS:[[f32;4];4]=[[14.,-5.,15.,5.],[21.,-5.,22.,5.],[14.,-5.,22.,-4.],[14.,4.,22.,5.]];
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

fn main() {
 let alternative=[0.,18.];
 assert!(rr_core::escape::route(START,alternative,clear).is_some());
 let mut memory=Memory::default();let mut attempts=Vec::new();
 for tick in 1..=302 {
  let calls=RefCell::new(Vec::new());let endpoints=RefCell::new(Vec::new());let mut budget=1;
  let result=memory.tick_with_goals(1./60.,START,0.,[0.,1.],||[PREFERRED,PREFERRED,alternative],true,&mut budget,
   |p|{endpoints.borrow_mut().push(p);clear(p,p)},
   |a,b|{calls.borrow_mut().push([a[0].to_bits(),a[1].to_bits(),b[0].to_bits(),b[1].to_bits()]);clear(a,b)});
  if budget==0 {
   attempts.push(tick);println!("ATTEMPT {tick} budget={budget} result={result:?} calls={} endpoints={:?} retained_goal={:?}",calls.borrow().len(),endpoints.borrow(),memory.current_goal());
   for row in calls.borrow().iter(){println!("{:08x},{:08x},{:08x},{:08x}",row[0],row[1],row[2],row[3]);}
  } else {assert!(calls.borrow().is_empty());}
 }
 assert_eq!(attempts,[181,302]);
}
