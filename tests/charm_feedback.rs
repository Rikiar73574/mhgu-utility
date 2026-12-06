#[path="../mod/src/charm_rng.rs"]mod charm_rng;
#[path="../mod/src/charm_targets.rs"]mod charm_targets;
#[path="../mod/src/charm_search.rs"]mod charm_search;
#[path="../mod/src/charm_feedback.rs"]mod charm_feedback;
use charm_rng::{Rng,Charm,Status};
use charm_feedback::*;
#[test]fn expired_targets_advance_but_live_targets_stay(){assert!(needs_next(Some(Status::Missed)));assert!(needs_next(Some(Status::Lost)));assert!(needs_next(None));assert!(!needs_next(Some(Status::Now)));assert!(!needs_next(Some(Status::Upcoming(4))));}
#[test]fn actual_charm_wins_over_timing_offset(){let a=Rng([1,2,3,4]);let mut b=a;b.step();let c=Charm{trees:[18,70],points:[4,2],slots:2,..Charm::default()};let swapped=Charm{trees:[70,18],points:[2,4],..c};assert_eq!(assess(a,b,c,&[swapped]),Outcome::Success(0));assert_eq!(assess(a,b,c,&[]),Outcome::Early(1));assert_eq!(assess(b,a,c,&[]),Outcome::Late(1));assert_eq!(assess(a,a,c,&[]),Outcome::Mismatch);assert_eq!(assess(Rng([0;4]),a,c,&[]),Outcome::Unknown);}
#[test]fn timing_estimates_use_rng_rate_and_observed_frame_duration(){assert_eq!(timing_estimate(6,60.,1./30.),Some((3,100)));assert_eq!(timing_estimate(6,60.,1./60.),Some((6,100)));assert_eq!(timing_estimate(6,120.,1./30.),Some((2,50)));assert_eq!(timing_estimate(6,0.,1./30.),None);}
#[test]fn press_estimate_uses_measured_rate_and_configured_input_lead(){assert_eq!(press_eta(60,Some(60.),0),Some(1.));assert_eq!(press_eta(60,Some(60.),250),Some(0.75));assert_eq!(press_eta(5,Some(5.),200),Some(0.8));assert_eq!(press_eta(1,Some(60.),100),Some(0.));assert_eq!(press_eta(0,Some(60.),0),Some(0.));assert_eq!(press_eta(30,None,0),None);assert_eq!(press_eta(30,Some(0.),0),None);assert_eq!(press_eta(30,Some(f32::NAN),0),None);}
