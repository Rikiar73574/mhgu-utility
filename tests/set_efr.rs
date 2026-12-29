#[path="../mod/src/set_efr.rs"]mod set_efr;
use set_efr::*;
fn close(a:f32,b:f32){assert!((a-b).abs()<0.01,"{a} != {b}");}
#[test]fn unbuffed_and_weak_point_are_distinct_and_not_dps(){
 let mut p=[0i16;206];p[18]=20;p[70]=10;p[71]=10;
 let r=estimate(180,0,Some(4),&p);close(r.raw,200.0);assert_eq!(r.affinity,10);assert_eq!(r.weak_affinity,60);close(r.efr,246.0);close(r.weak_efr,276.0);
}
#[test]fn caps_affinity_and_crit_boost_does_not_change_negative_crits(){
 let mut p=[0i16;206];p[75]=10;p[71]=10;
 let r=estimate(200,80,Some(5),&p);assert_eq!(r.weak_affinity,100);close(r.weak_efr,369.6);
 let r=estimate(200,-20,Some(5),&p);close(r.efr,250.8);
 p[76]=10;let r=estimate(200,-100,None,&p);close(r.efr,212.5);
 p[70]=-20;assert_eq!(estimate(200,-100,None,&p).weak_affinity,-65);
}
#[test]fn raw_penalties_bludgeoner_and_sharpness_are_explicit(){
 let mut p=[0i16;206];p[18]=-20;p[70]=-15;
 let r=estimate(100,0,None,&p);close(r.raw,85.0);assert_eq!(r.affinity,-10);close(r.efr,82.875);
 p.fill(0);p[39]=10;close(estimate(100,0,Some(3),&p).efr,115.5);close(estimate(100,0,Some(4),&p).efr,120.0);close(estimate(100,0,Some(6),&p).efr,139.0);
}

#[test]fn highest_sharpness_uses_handicraft_and_never_invents_a_gauge(){
 let gauges=[[1,1,1,1,0,0,0],[1,1,1,1,1,0,0],[1,1,1,1,1,1,0]];
 assert_eq!(best_sharpness(&gauges,0),Some(3));assert_eq!(best_sharpness(&gauges,10),Some(4));assert_eq!(best_sharpness(&gauges,15),Some(5));assert_eq!(best_sharpness(&[[0;7];3],0),None);
}

#[test]fn unsupported_compound_bonuses_are_not_silently_ignored(){
 let mut p=[0i16;206];p[18]=20;assert!(supported(&p));p[150]=10;assert!(!supported(&p));p[150]=0;p[187]=10;assert!(!supported(&p));
}

#[test]fn element_applies_skills_sharpness_and_weapon_specific_crits_separately(){
 let mut p=[0i16;206];p[27]=15;p[32]=10;p[74]=10;
 let e=element(30,27,3,Some(5),20,70,&p);
 close(e.value,42.0);close(e.effective,50.5575);close(e.weak_effective,58.82625);
 p.fill(0);p[27]=-10;let e=element(30,27,0,Some(0),-50,-10,&p);close(e.value,22.0);close(e.effective,5.5);close(e.weak_effective,5.5);
 p.fill(0);p[74]=10;close(element(30,28,0,None,100,100,&p).effective,36.0);
}
