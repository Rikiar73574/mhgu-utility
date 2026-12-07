#![allow(dead_code)]
#[path="../mod/src/set_efr.rs"]mod set_efr;
#[path="../build/generated/set_data.rs"]mod set_data;
#[path="../mod/src/set_offense.rs"]mod set_offense;
use set_offense::*;
fn lance()->Weapon{Weapon{raw:180,affinity:0,kind:6,sharp:[[10,4,20,30,6,0,0],[10,4,20,30,11,0,0],[10,4,20,30,12,4,0]],elements:[(0,0);2]}}
fn close(a:f32,b:f32){assert!((a-b).abs()<0.02,"{a} != {b}");}
#[test]fn weak_point_reference_and_native_compounds(){
 for (tree,value) in [(0,216.0),(18,228.0),(71,243.0),(194,253.8),(150,232.2),(187,240.0),(155,237.6)]{
  let mut p=[0;206];if tree>0{p[tree]=10;}let m=metrics(lance(),&p).unwrap();close(m.weak_raw,value);
 }
 let mut p=[0;206];p[71]=10;p[75]=10;close(metrics(lance(),&p).unwrap().weak_raw,259.2);
}
#[test]fn compounds_choose_strongest_leaf_without_adding_points(){
 let mut p=[0;206];p[152]=10;p[18]=15;close(metrics(lance(),&p).unwrap().weak_raw,240.0);
 p.fill(0);p[150]=10;p[70]=10;close(metrics(lance(),&p).unwrap().weak_raw,232.2);
 p[70]=-10;assert!(metrics(lance(),&p).is_none());
 p.fill(0);p[197]=10;p[32]=-10;assert!(metrics(lance(),&p).is_none());
 // Non-offensive compounds, including nested Steady Hand, remain valid.
 for tree in [138,145,156,174,181,198]{p.fill(0);p[tree]=10;close(metrics(lance(),&p).unwrap().weak_raw,216.0);}
}
#[test]fn conditional_and_action_specific_skills_do_not_invent_uptime(){
 for tree in [11,12,40,41,44,77,93,94,95,97,98,99,100,101,107,144,147,151,158,180,190,192,196,200,202]{
  let mut p=[0;206];p[tree]=15;
  let expected=if tree==158{232.2}else{216.0};close(metrics(lance(),&p).unwrap().weak_raw,expected);
 }
}
#[test]fn balanced_objective_uses_relative_gains_and_both_attributes(){
 let mut w=lance();w.elements=[(27,30),(0,0)];let p=[0;206];let base=metrics(w,&p).unwrap();assert_eq!(base.score,1_000_000);
 let mut raw=p;raw[18]=20;let r=metrics(w,&raw).unwrap();assert!((r.score as i64-1_111_111).abs()<=1);
 let mut elem=p;elem[27]=15;let e=metrics(w,&elem).unwrap();assert_eq!(e.score,1_300_000);assert!(e.score>r.score);
 w.elements=[(27,30),(28,30)];let e=metrics(w,&elem).unwrap();close(e.weak_element,36.65625);assert!((e.score as i64-1_150_000).abs()<=1);
 w.elements=[(27,30),(3,20)];let e=metrics(w,&elem).unwrap();close(e.weak_element,20.71875);assert_eq!(e.score,1_300_000);
 w.elements=[(1,20),(3,20)];let e=metrics(w,&elem).unwrap();close(e.element,0.0);assert_eq!(e.score,216_000);
}
#[test]fn elemental_crit_uses_expanded_affinity_and_weapon_factor(){
 let mut w=lance();w.kind=3;w.elements=[(27,30),(0,0)];w.affinity=20;
 let mut p=[0;206];p[27]=15;p[32]=10;p[74]=10;p[71]=10;p[35]=15;
 let e=metrics(w,&p).unwrap();close(e.element,50.5575);close(e.weak_element,58.82625);
}
#[test]fn seed_preferences_and_partial_progress_measure_actual_improvements(){
 let w=lance();assert!(preference(w,71,10)>preference(w,18,10));assert_eq!(preference(w,94,15),0);assert_eq!(preference(w,27,15),0);
 let mut p=[0;206];p[71]=5;assert!(progress(w,&p)>0);p[71]=0;p[94]=9;assert_eq!(progress(w,&p),0);
 p.fill(0);p[150]=5;assert!(progress(w,&p)>0);p[150]=10;p[70]=5;assert_eq!(progress(w,&p),0);
}
#[test]fn validates_missing_sharpness_and_handles_zero_element(){
 let mut w=lance();w.elements=[(27,0),(0,0)];assert_eq!(metrics(w,&[0;206]).unwrap().score,216_000);
 w.sharp=[[0;7];3];assert!(metrics(w,&[0;206]).is_none());w.kind=11;assert!(metrics(w,&[0;206]).is_some());w.kind=14;assert!(metrics(w,&[0;206]).is_none());
 w=lance();w.raw=0;assert_eq!(metrics(w,&[0;206]).unwrap().score,0);w.elements=[(27,30),(0,0)];assert!(metrics(w,&[0;206]).is_none());
}
#[test]fn separate_penalties_apply_and_only_same_leaf_conflicts_are_unsupported(){
 let mut w=lance();w.elements=[(27,30),(0,0)];
 let mut p=[0;206];p[197]=10;p[27]=-10;
 // General Element Up and Fire Down are different trees and both apply.
 close(metrics(w,&p).unwrap().weak_element,24.0*1.0625);
 p.fill(0);p[18]=-10;close(metrics(w,&p).unwrap().weak_raw,210.0);
 p.fill(0);p[152]=10;p[70]=-10;close(metrics(w,&p).unwrap().weak_raw,237.0);
 p.fill(0);p[71]=10;p[75]=10;
 let no_element_crit=metrics(w,&p).unwrap();p[74]=10;let element_crit=metrics(w,&p).unwrap();
 close(element_crit.weak_element/no_element_crit.weak_element,1.125);
 assert!(element_crit.score>no_element_crit.score);
}

#[test]fn cycle_consumes_actual_gauge_and_preserves_peak(){
 let mut w=lance();w.raw=100;w.elements=[(27,20),(0,0)];
 w.sharp=[[10,4,20,20,4,2,0];3];
 let m=sustained(w,&[0;206]).unwrap();
 // Ten white and twenty blue contacts; green is outside the combat stretch.
 close(m.raw,3720.0/30.0);close(m.weak_raw,3720.0/30.0);
 close(m.element,650.0/30.0);close(m.weak_element,650.0/30.0);
 close(metrics(w,&[0;206]).unwrap().raw,132.0);
}

#[test]fn sustained_razor_sharp_and_blunt_edge_change_consumption(){
 let mut w=lance();w.raw=100;w.elements=[(27,20),(0,0)];w.sharp=[[10,4,20,20,4,2,0];3];
 let mut p=[0;206];p[36]=10;let m=sustained(w,&p).unwrap();
 close(m.raw,7440.0/60.0);close(m.element,1300.0/60.0);assert_eq!(m.score,1_000_000);
 p[36]=-10;let m=sustained(w,&p).unwrap();close(m.raw,1860.0/15.0);close(m.element,325.0/15.0);assert_eq!(m.score,1_000_000);
}
#[test]fn sustained_handicraft_selects_full_row_and_bludgeoner_follows_color(){
 let mut w=lance();w.raw=100;w.sharp=[[10,4,20,20,4,2,0],[10,4,20,20,4,4,0],[10,4,20,20,4,10,0]];
 let mut p=[0;206];p[35]=10;close(sustained(w,&p).unwrap().raw,126.0);
 p[35]=15;close(sustained(w,&p).unwrap().raw,9000.0/70.0);
 p.fill(0);p[39]=10;close(sustained(w,&p).unwrap().raw,3720.0/30.0);
}
#[test]fn cycle_handles_low_sharpness_gunners_and_invalid_inputs(){
 let mut w=lance();w.raw=100;w.elements=[(27,20),(0,0)];w.sharp=[[1,1,1,0,0,0,0];3];
 let m=sustained(w,&[0;206]).unwrap();close(m.raw,100.0);close(m.element,15.0);
 w.sharp=[[0;7];3];assert!(sustained(w,&[0;206]).is_none());
 for kind in 11..=13{w.kind=kind;let m=sustained(w,&[0;206]).unwrap();close(m.raw,100.0);close(m.element,20.0);}
 w.kind=14;assert!(sustained(w,&[0;206]).is_none());
 w=lance();w.raw=0;w.elements=[(27,20),(0,0)];assert!(sustained(w,&[0;206]).is_none());
 let mut p=[0;206];p[152]=10;p[18]=-10;assert!(sustained(lance(),&p).is_none());
}
#[test]fn sustained_compounds_follow_native_sharpness_leaves(){
 let mut w=lance();w.raw=100;w.sharp=[[10,4,20,20,4,2,0];3];
 for tree in [146,156,164,174,181]{
  let mut p=[0;206];p[tree]=10;let mut reference=[0;206];for &(source,leaf,tier)in set_data::OFFENSE_COMPONENTS{if usize::from(source)==tree{reference[leaf as usize]=i16::from(tier);}}close(sustained(w,&p).unwrap().raw,sustained(w,&reference).unwrap().raw);
  close(metrics(w,&p).unwrap().raw,132.0);
  p[36]=10;let mut reference=[0;206];for &(source,leaf,tier)in set_data::OFFENSE_COMPONENTS{if usize::from(source)==tree{reference[leaf as usize]=i16::from(tier);}}close(sustained(w,&p).unwrap().raw,sustained(w,&reference).unwrap().raw);
  p[36]=-10;assert!(sustained(w,&p).is_none());
 }
 for tree in [157,198]{let mut p=[0;206];p[tree]=10;close(sustained(w,&p).unwrap().raw,3720.0/30.0);}
}
#[test]fn seed_preferences_use_sustained_sharpness_and_partial_razor_sharp(){
 let mut w=lance();w.raw=100;w.sharp=[[10,4,20,20,4,2,0];3];
 let mut razor=[0;206];razor[36]=10;let gain=sustained(w,&razor).unwrap().score-sustained(w,&[0;206]).unwrap().score;assert_eq!(gain,0);assert_eq!(preference(w,36,10),gain);
 assert_eq!(preference(w,181,10),gain);
 let mut p=[0;206];p[36]=5;assert_eq!(progress(w,&p),gain/2);
 p[36]=10;assert_eq!(progress(w,&p),0);
}

#[test]fn full_white_blue_window_keeps_damage_and_longevity_separate(){
 let w=Weapon{raw:170,affinity:30,kind:6,sharp:[[20,14,6,24,14,2,0];3],elements:[(0,0);2]};
 let mut current=[0;206];current[18]=20;current[70]=15;current[71]=10;
 let mut razor=current;razor[18]=15;razor[36]=10;
 let a=sustained(w,&current).unwrap();let b=sustained(w,&razor).unwrap();
 assert!(a.weak_raw>b.weak_raw,"Attack L must retain its per-contact damage advantage");
 close(cycle(w,&current).unwrap().hits,80.0);close(cycle(w,&razor).unwrap().hits,160.0);
 close(a.weak_raw,(10.0*313.5+70.0*285.0)/80.0);
 close(b.weak_raw,(20.0*305.25+140.0*277.5)/160.0);
 close(metrics(w,&current).unwrap().weak_raw,313.5);
 close(metrics(w,&razor).unwrap().weak_raw,305.25);
}
#[test]fn speed_sharpening_is_convenience_not_a_damage_bonus(){
 let w=lance();let mut p=[0;206];p[34]=10;
 close(sustained(w,&p).unwrap().weak_raw,sustained(w,&[0;206]).unwrap().weak_raw);
 assert_eq!(preference(w,34,10),0);
 close(metrics(w,&p).unwrap().raw,metrics(w,&[0;206]).unwrap().raw);
}
