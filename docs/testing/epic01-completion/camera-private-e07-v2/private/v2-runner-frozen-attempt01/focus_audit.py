"""Independent interpolation audit from actual pre-camera component/time reads.
No caller-provided expected trajectory; constants mirror declared focus offsets only.
"""
import math

def audit_row(row):
 d=row.get('production_decision');anchors=row.get('input_anchors_before_camera')
 if not d or not anchors:return {'valid':False,'reason':'actual producer/component anchors missing'}
 source=next((s for s in anchors['sources'] if s['rider_entity']==d['followed_entity']),None)
 if source is None:return {'valid':False,'reason':'actual followed source missing'}
 alpha=anchors['fixed_overstep_fraction']
 if abs(alpha-row['fixed_overstep_fraction'])>1e-7 or abs(alpha-d['fixed_overstep_fraction'])>1e-7:return {'valid':False,'reason':'camera/interpolation clock changed during presentation'}
 if anchors['fixed_elapsed_s']!=row['fixed_elapsed_s'] or anchors['fixed_elapsed_s']!=d['fixed_elapsed_s']:return {'valid':False,'reason':'fixed elapsed changed during presentation'}
 if source['recovering']!=d['recovering']:return {'valid':False,'reason':'recovery selection changed during presentation'}
 physical=source['source_translation'];previous=source['previous_translation'];current=source['current_translation'];history_used=physical is not None and previous is not None and current is not None
 if physical is None:
  position=source['actual_road_fallback'];offset=1. if source['recovering'] else 1.2
 elif history_used:
  position=[p+(c-p)*alpha for p,c in zip(previous,current)];offset=.3 if source['recovering'] else 1.2
 else:position=physical;offset=.3 if source['recovering'] else 1.2
 expected=[position[0],position[1]+offset,position[2]]
 # Predeclared f32 coordinate-scaled arithmetic tolerance, not a perceptual jitter allowance.
 tolerance=1e-4+max(map(abs,expected))*2e-7
 error=math.dist(expected,d['focus']);span=math.dist(previous,current) if history_used else 0.
 current_only_error=math.dist([current[0],current[1]+offset,current[2]],d['focus']) if history_used else None
 return {'valid':math.isfinite(error) and error<=tolerance,'reason':None if math.isfinite(error) and error<=tolerance else 'focus disagrees with independent raw history/alpha anchors','error_m':error,'tolerance_m':tolerance,'expected_from_observed_components':expected,'history_used':history_used,'actual_history_span_m':span,'actual_current_only_focus_error_m':current_only_error,'moving_interpolation_observable':history_used and span>tolerance and 0.<alpha<1.}
