#[path="../mod/src/charm_rng.rs"]mod charm_rng;
#[path="fixtures/charm_native.rs"]mod fixtures;
use charm_rng::*;
#[test]fn native_charm_generation_and_consumed_state(){for &(before,item,mode,after,trees,points,slots,kind)in fixtures::CASES{let mut rng=Rng(before);let c=generate(&mut rng,item,mode==0).unwrap();assert_eq!((c.trees,c.points,c.slots,c.kind,rng.0),(trees,points,slots,kind,after),"item={item} appraisal={}",mode==0);}}
#[test]fn unsupported_item_does_not_advance_rng(){let mut r=Rng([1,2,3,4]);assert!(generate(&mut r,0,true).is_none());assert_eq!(r.0,[1,2,3,4]);}
#[test]fn target_tracking_survives_extra_draws_and_detects_miss(){let start=Rng([123,456,789,1011]);let mut target=start;for _ in 0..80{target.step();}let mut track=Target::new(start,target,80);let mut now=start;for _ in 0..43{now.step();}assert_eq!(track.update(now),Status::Upcoming(37));for _ in 0..38{now.step();}assert_eq!(track.update(now),Status::Missed);}
#[test]fn exact_target_and_deadline(){let r=Rng([4,3,2,1]);let mut t=Target::new(r,r,0);assert_eq!(t.update(r),Status::Now);assert!(!reachable(300,60.0,3.0));assert!(reachable(60,60.0,3.0));assert!(!reachable(0,60.0,0.2));}

#[path="fixtures/charm_batches.rs"]mod native_batches;
#[test]fn entire_native_appraisal_batch_matches(){for &(before,after,actual)in native_batches::BATCHES{let result=appraise(Rng(before),&[355,355,355,355,354,354,354,354]).unwrap();assert_eq!(result.len,8);assert_eq!(result.after.0,after);for (i,(trees,points,slots,kind))in actual.into_iter().enumerate(){let c=result.charms[i];assert_eq!((c.trees,c.points,c.slots,c.kind),(trees,points,slots,kind),"position={i}");}}}

#[path="fixtures/charm_runtime_batches.rs"]mod runtime_batches;
#[test]fn real_appraise_transactions_match_whole_batch(){for &(before,after,expected)in runtime_batches::BATCHES{let b=appraise(Rng(before),&[355,355,355,355,354,354,354,354]).unwrap();assert_eq!(b.after.0,after);for (i,actual)in expected.into_iter().enumerate(){let c=b.charms[i];assert_eq!((c.trees,c.points,c.slots,c.kind),actual);}}}
#[test]fn ancient_shard_preserves_rng_order_for_later_charms(){let start=Rng([1340973209,3686438182,4022501443,1259462706]);let items=[354,354,354,354,354,353,355,355,355,355,355,355,358,355];let mut expected=start;for &item in &items{if item==358{expected.step();}else{generate(&mut expected,item,true).unwrap();}}let b=appraise(start,&items).expect("mixed appraisal rejected");assert_eq!(b.len,14);assert_eq!(b.charms[12].item,358);assert_eq!(b.charms[12].trees,[0,0]);assert_eq!(b.after,expected);let mut after_shard=appraise(start,&items[..12]).unwrap().after;after_shard.step();assert_eq!(b.charms[13],generate(&mut after_shard,355,true).unwrap());}
