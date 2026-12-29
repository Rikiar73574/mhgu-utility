//! Temporary appraisal-only pacing. Never changes the saved FPS cap or RNG.
use crate::charm_rng::Rng;
pub const TICKS_PER_SECOND:u64=19_200_000;
pub fn wall_seconds(ticks:u64)->f32{ticks as f32/TICKS_PER_SECOND as f32}
pub fn sleep_ns(last:u64,now:u64,fps:u32)->u64{if !(5..=10).contains(&fps){return 0;}let period=TICKS_PER_SECOND/fps as u64;let remaining=period.saturating_sub(now.saturating_sub(last));remaining*1_000_000_000/TICKS_PER_SECOND}
/// Measurements from actual RNG and monotonic wall-time samples. Native menu
/// countdown is a separate clock; a slow game tick must not look like wall time.
pub struct Observation{pub rate:Option<f32>,pub frame_seconds:f32,pub wall_remaining:Option<f32>,elapsed:f32,advances:u32,frames:u32,last_native:Option<f32>,native_drop:f32}
impl Observation{
 pub const fn new()->Self{Self{rate:None,frame_seconds:1.0/60.0,wall_remaining:None,elapsed:0.0,advances:0,frames:0,last_native:None,native_drop:0.0}}
 pub fn reset(&mut self){*self=Self::new();}
 pub fn observe(&mut self,advances:Option<u32>,dt:f32,native_seconds:f32){
  let Some(n)=advances else{self.reset();return;};if !dt.is_finite()||dt<=0.0||!native_seconds.is_finite(){self.reset();return;}
  if let Some(last)=self.last_native{if native_seconds>last{self.reset();}else{self.native_drop+=last-native_seconds;}}
  self.last_native=Some(native_seconds);self.elapsed+=dt;self.frames+=1;self.advances=self.advances.saturating_add(n);
  if self.elapsed>=0.5{
   self.rate=if self.advances>0{Some(self.advances as f32/self.elapsed)}else{None};
   self.frame_seconds=self.elapsed/self.frames as f32;
   self.wall_remaining=if self.native_drop>0.0{Some(native_seconds*self.elapsed/self.native_drop)}else{None};
   self.elapsed=0.0;self.advances=0;self.frames=0;self.native_drop=0.0;
  }
 }
}
pub struct Slowdown{pub active:bool,pub normal_rate:f32,pub slow_rate:f32,target:Option<Rng>,fps:u32,pub normal_frame:f32,started:u64,cooldown_until:u64,blocked:Option<Rng>}
impl Slowdown{
 pub const fn new()->Self{Self{active:false,normal_rate:60.0,slow_rate:10.0,target:None,fps:0,normal_frame:1.0/60.0,started:0,cooldown_until:0,blocked:None}}
 pub fn update(&mut self,target:Option<Rng>,remaining:u32,rate:f32,frame:f32,seconds:f32,enabled:bool,fps:u32,window_ms:u32,now:u64)->bool{
  let same=self.active&&self.target==target&&self.fps==fps;
  let base_rate=if self.active{self.normal_rate}else{rate};let base_frame=if self.active{self.normal_frame}else{frame};
  let valid=enabled&&target.is_some()&&(5..=10).contains(&fps)&&(500..=10_000).contains(&window_ms)&&base_rate.is_finite()&&base_rate>0.0&&base_frame.is_finite()&&base_frame>0.0&&seconds.is_finite()&&seconds>1.0;
  let projected=if self.active{self.slow_rate}else{base_rate*(base_frame*fps as f32).min(1.0)};
  // Native countdown is game time, not seconds on the monotonic wall clock.
  let fits=projected>0.0;
  if self.active{
   let budget=window_ms as u64*TICKS_PER_SECOND/1000+TICKS_PER_SECOND/self.fps.max(1)as u64;
   if same&&valid&&fits&&now.saturating_sub(self.started)<budget{return true;}
   self.active=false;self.blocked=self.target;self.cooldown_until=now.saturating_add(2*TICKS_PER_SECOND);self.target=target;return false;
  }
  if !valid||!fits||target==self.blocked||now<self.cooldown_until||remaining as f32/projected>window_ms as f32/1000.0{return false;}
  self.normal_rate=base_rate;self.normal_frame=base_frame;self.slow_rate=projected;
  self.active=true;self.target=target;self.fps=fps;self.started=now;true
 }
}
#[cfg(target_arch="arm")]pub fn clock()->u64{unsafe{let lo:u32;let hi:u32;core::arch::asm!("svc #0x1e",out("r0")lo,out("r1")hi,options(nostack));(u64::from(hi)<<32)|u64::from(lo)}}
#[cfg(target_arch="arm")]pub fn pace(last:&mut u64,fps:u32){let now=clock();if *last==0{*last=now;}let ns=sleep_ns(*last,now,fps);if ns>0{unsafe{core::arch::asm!("svc #0x0b",inlateout("r0")ns as u32=>_,inlateout("r1")0u32=>_,options(nostack));}}*last=clock();}
