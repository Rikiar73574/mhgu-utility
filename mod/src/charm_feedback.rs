//! Appraisal feedback uses the accepted native transaction, never an ETA.
use crate::{charm_rng::{Rng,Charm,Status},charm_search::same_charm};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Outcome{Success(usize),Early(u32),Late(u32),Mismatch,Unknown}
pub fn needs_next(status:Option<Status>)->bool{matches!(status,None|Some(Status::Missed|Status::Lost))}
fn distance(mut a:Rng,b:Rng)->Option<u32>{for n in 0..=8192{if a==b{return Some(n);}a.step();}None}
pub fn assess(actual:Rng,target:Rng,desired:Charm,results:&[Charm])->Outcome{
 if let Some(i)=results.iter().position(|&c|same_charm(c,desired)){return Outcome::Success(i);}
 if actual==target{return Outcome::Mismatch;}
 if let Some(n)=distance(actual,target){return Outcome::Early(n);}
 if let Some(n)=distance(target,actual){return Outcome::Late(n);}Outcome::Unknown
}
/// Estimates only: RNG advances are not game frames. Use the observed rate.
pub fn timing_estimate(advances:u32,rate:f32,frame_seconds:f32)->Option<(u32,u32)>{if !rate.is_finite()||rate<=0.0||!frame_seconds.is_finite()||frame_seconds<=0.0{return None;}let seconds=advances as f32/rate;Some(((seconds/frame_seconds+0.5)as u32,(seconds*1000.0+0.5)as u32))}
/// Manual press estimate only. A configured lead is not measured input latency;
/// keep the RNG target countdown separate and require a current observed rate.
pub fn press_eta(remaining:u32,rate:Option<f32>,lead_ms:u32)->Option<f32>{let rate=rate?;if !rate.is_finite()||rate<=0.0{return None;}Some((remaining as f32/rate-lead_ms as f32/1000.0).max(0.0))}
