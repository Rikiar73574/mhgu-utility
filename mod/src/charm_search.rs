//! Exhaustive, incremental search of future appraisal starts. One charm per step.
use crate::{charm_rng::{Rng,Charm,generate},charm_targets::Preferences};
pub const ROWS:usize=15;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Hit{pub state:Rng,pub distance:i32,pub index:usize,pub rule:usize,pub charm:Charm}
impl Hit{const fn empty()->Self{Self{state:Rng([0;4]),distance:0,index:0,rule:0,charm:Charm{item:0,trees:[0;2],points:[0;2],slots:0,kind:0}}}}
pub struct Scanner{pub rows:[Hit;ROWS],pub count:usize,pub finished:bool,pub scanned:u32,last:Rng,cursor:Rng,distance:i32,working:Rng,position:usize}
fn advance(mut r:Rng,n:u32)->Rng{for _ in 0..n{r.step();}r}
impl Scanner{
 pub const fn empty()->Self{Self{rows:[Hit::empty();ROWS],count:0,finished:false,scanned:0,last:Rng([0;4]),cursor:Rng([0;4]),distance:0,working:Rng([0;4]),position:0}}
 pub fn new(now:Rng,minimum:u32)->Self{let mut s=Self::empty();s.last=now;s.cursor=advance(now,minimum);s.working=s.cursor;s.distance=minimum as i32;s}
 /// Preserve already-tested/pinned states while time and background RNG advance.
 pub fn sync(&mut self,now:Rng,minimum:u32)->bool{let mut state=self.last;let mut draws=None;for i in 0..=8192{if state==now{draws=Some(i);break;}state.step();}let Some(n)=draws else{return false;};self.last=now;self.distance=self.distance.saturating_sub(n);for r in &mut self.rows[..self.count]{r.distance=r.distance.saturating_sub(n);}
  let mut keep=0;for i in 0..self.count{if self.rows[i].distance>1{self.rows[keep]=self.rows[i];keep+=1;}}self.count=keep;
  if self.distance<(minimum as i32){let d=if self.count==0{minimum}else{minimum.max(self.rows[self.count-1].distance as u32+1)};self.cursor=advance(now,d);self.working=self.cursor;self.position=0;self.distance=d as i32;self.finished=false;}true
 }
 pub fn trim_deadline(&mut self,horizon:u32){let mut keep=0;for i in 0..self.count{if self.rows[i].distance>1&&self.rows[i].distance as u32<=horizon{self.rows[keep]=self.rows[i];keep+=1;}}self.count=keep;}
 fn next(&mut self){self.cursor.step();self.distance=self.distance.saturating_add(1);self.position=0;self.working=self.cursor;self.scanned=self.scanned.saturating_add(1);}
 /// Returns false when full or beyond the current deadline. A larger deadline
 /// can resume the same scan later; no arbitrary spacing skips RNG positions.
 pub fn step(&mut self,items:&[u16],preferences:&Preferences,horizon:u32)->bool{
  self.finished=self.distance>horizon as i32;if self.finished||self.count==ROWS||items.is_empty(){return false;}
  let Some(charm)=generate(&mut self.working,items[self.position],true)else{self.finished=true;return false;};
  if let Some(rule)=preferences.find(charm){if !self.rows[..self.count].iter().any(|r|r.state==self.cursor){self.rows[self.count]=Hit{state:self.cursor,distance:self.distance,index:self.position,rule,charm};self.count+=1;}self.next();}
  else{self.position+=1;if self.position==items.len(){self.next();}}
  true
 }
}

/// Equipment identity for grouping: the complete skill/point pair and slots.
/// Source tier, talisman rarity, position and RNG state remain on each Hit.
pub fn same_charm(a:Charm,b:Charm)->bool{a.slots==b.slots&&((a.trees==b.trees&&a.points==b.points)||(a.trees==[b.trees[1],b.trees[0]]&&a.points==[b.points[1],b.points[0]]))}
#[derive(Clone,Copy)]pub struct Group{pub indices:[u8;ROWS],pub count:usize}
impl Group{const fn empty()->Self{Self{indices:[0;ROWS],count:0}}}
pub struct Groups{pub rows:[Group;ROWS],pub count:usize}
/// References the original individual opportunities. Never merges adjacent
/// states into a time range, nor discards their batch positions/results.
pub fn groups(hits:&[Hit])->Groups{let mut out=Groups{rows:[Group::empty();ROWS],count:0};for (index,hit)in hits.iter().take(ROWS).enumerate(){let mut found=None;for i in 0..out.count{if same_charm(hits[out.rows[i].indices[0]as usize].charm,hit.charm){found=Some(i);break;}}let i=found.unwrap_or_else(||{let i=out.count;out.count+=1;i});let g=&mut out.rows[i];g.indices[g.count]=index as u8;g.count+=1;}out}
