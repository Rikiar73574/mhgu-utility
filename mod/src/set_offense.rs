//! Unbuffed peak and sharpening-cycle indices, not measured DPS. Weakness
//! Exploit assumes a physical hitzone >=45. Conditional, draw, ammo/shot,
//! phial and charge effects are excluded. Cycle timing is an explicit model.
use crate::{set_data,set_efr};

#[derive(Clone,Copy,Debug)]
pub struct Weapon{pub raw:u16,pub affinity:i16,pub kind:u8,pub sharp:[[u8;7];3],pub elements:[(u8,u16);2]}
#[derive(Clone,Copy,Debug)]
pub struct Metrics{pub raw:f32,pub weak_raw:f32,pub element:f32,pub weak_element:f32,pub score:u32}

/// Shared comparison assumptions, not measured animation or weapon DPS.
pub const CONTACTS_PER_SECOND:f32=2.0;
#[derive(Clone,Copy,Debug)]
pub struct Cycle{pub metrics:Metrics,pub hits:f32,pub through:u8,pub sharpen_seconds:f32}

pub fn effective_points(points:&[i16;206])->Option<[i16;206]>{
 let mut p=*points;
 // Unknown compound identities must never produce a silently partial index.
 for tree in 138..203{if points[tree]>=10&&!set_data::KNOWN_COMPOUND_TREES.contains(&(tree as u8)){return None;}}
 for &(source,leaf,tier) in set_data::OFFENSE_COMPONENTS{
  if points[usize::from(source)]<10{continue;}
  let t=usize::from(leaf);
  // The game's precedence for a compound and an opposing negative skill has
  // not been established. Ordinary penalties in other trees still apply.
  if points[t]<=-10{return None;}
  p[t]=p[t].max(i16::from(tier));
 }
 Some(p)
}

fn indices(w:Weapon,p:&[i16;206])->Option<Metrics>{
 if w.kind>13{return None;}
 let color=if w.kind>=11{None}else{Some(set_efr::best_sharpness(&w.sharp,p[35])?)};
 at_color(w,p,color)
}

fn at_color(w:Weapon,p:&[i16;206],color:Option<u8>)->Option<Metrics>{
 let raw=set_efr::estimate(w.raw,w.affinity,color,p);
 let mut element=0.0;let mut weak_element=0.0;
 let attributes=w.elements.iter().filter(|&&(tree,value)|tree!=0&&value>0).count().max(1)as f32;
 for &(tree,value)in &w.elements{
  if !(27..=31).contains(&tree)||value==0{continue;}
  let e=set_efr::element(value,tree,w.kind,color,raw.affinity,raw.weak_affinity,p);
  element+=e.effective/attributes;weak_element+=e.weak_effective/attributes;
 }
 Some(Metrics{raw:raw.efr,weak_raw:raw.weak_efr,element,weak_element,score:0})
}

fn scored(w:Weapon,points:&[i16;206],base:Metrics)->Option<Metrics>{
 let p=effective_points(points)?;score(indices(w,&p)?,base)
}

fn score(mut m:Metrics,base:Metrics)->Option<Metrics>{
 let score=if base.weak_element>0.0{
  if base.weak_raw<=0.0{return None;}
  1_000_000.0*(m.weak_raw/base.weak_raw)*(m.weak_element/base.weak_element)
 }else{m.weak_raw*1000.0};
 if !score.is_finite(){return None;}
 m.score=(score.max(0.0)+0.5)as u32;Some(m)
}

/// Equal-blade elemental average. Status is excluded from elemental damage;
/// an element/status pair has half of the single-element index. That fixed
/// factor cancels when comparing relative gains on the same weapon.
pub fn metrics(w:Weapon,points:&[i16;206])->Option<Metrics>{
 scored(w,points,indices(w,&[0;206])?)
}

/// Repeatable sharpness cycle, including modeled sharpening downtime. Evaluate
/// each color boundary down to green and retain the best weak-point objective.
/// Below-green weapons use their best color rather than inventing higher colors.
/// One contact normally costs one sharpness unit; Razor Sharp uses mean cost.
pub fn sustained(w:Weapon,points:&[i16;206])->Option<Metrics>{
 scored_sustained(w,points,sustained_indices(w,&[0;206])?)
}

fn scored_sustained(w:Weapon,points:&[i16;206],base:Metrics)->Option<Metrics>{
 let p=effective_points(points)?;score(sustained_indices(w,&p)?,base)
}

fn sustained_indices(w:Weapon,p:&[i16;206])->Option<Metrics>{
 if w.kind>13{return None;}
 if w.kind>=11{return at_color(w,p,None);}
 Some(cycle_indices(w,p)?.metrics)
}

pub fn cycle(w:Weapon,points:&[i16;206])->Option<Cycle>{
 if w.kind>=11{return None;}
 cycle_indices(w,&effective_points(points)?)
}

fn cycle_indices(w:Weapon,p:&[i16;206])->Option<Cycle>{
 let row=if p[35]>=15{2}else if p[35]>=10{1}else{0};
 let top=set_efr::best_sharpness(&w.sharp,p[35])?;
 let cost=if p[36]>=10{0.5}else if p[36]<=-10{2.0}else{1.0};
 let sharpen_seconds=if p[34]>=10{1.0}else if p[34]<=-10{5.0}else{4.0};
 let downtime=sharpen_seconds*CONTACTS_PER_SECOND;
 let mut hits=0.0;let mut best=None;let mut best_score=-1.0;
 let mut sum=Metrics{raw:0.0,weak_raw:0.0,element:0.0,weak_element:0.0,score:0};
 for color in (usize::from(top.min(3))..=usize::from(top)).rev(){
  let contacts=f32::from(w.sharp[row][color])*5.0/cost;
  if contacts<=0.0{continue;}hits+=contacts;
  let m=at_color(w,p,Some(color as u8))?;
  sum.raw+=m.raw*contacts;sum.weak_raw+=m.weak_raw*contacts;
  sum.element+=m.element*contacts;sum.weak_element+=m.weak_element*contacts;
  let total=hits+downtime;
  let metrics=Metrics{raw:sum.raw/total,weak_raw:sum.weak_raw/total,element:sum.element/total,weak_element:sum.weak_element/total,score:0};
  let objective=if metrics.weak_element>0.0{metrics.weak_raw*metrics.weak_element}else{metrics.weak_raw};
  if objective>best_score{best_score=objective;best=Some(Cycle{metrics,hits,through:color as u8,sharpen_seconds});}
 }
 best
}

/// Positive objective gain for activating one native tier, used to focus seed
/// exploration. Compound bonuses are expanded exactly as in final scoring.
pub fn preference(w:Weapon,tree:u8,threshold:i16)->u32{
 if threshold<=0||usize::from(tree)>=206{return 0;}
 let Some(base)=sustained_indices(w,&[0;206])else{return 0;};
 let Some(start)=scored_sustained(w,&[0;206],base)else{return 0;};
 let mut p=[0;206];p[usize::from(tree)]=threshold;
 scored_sustained(w,&p,base).map_or(0,|m|m.score.saturating_sub(start.score))
}

/// Heuristic for unfinished offensive tiers only. It never replaces the final
/// arithmetic objective. No activation-table scan occurs inside this loop.
pub fn progress(w:Weapon,points:&[i16;206])->u32{
 let Some(base)=sustained_indices(w,&[0;206])else{return 0;};
 let Some(current)=scored_sustained(w,points,base)else{return 0;};
 let mut total=0u32;
 let mut consider=|tree:usize,target:i16|{
  let have=points[tree];if have<=0||have>=target{return;}
  let mut p=*points;p[tree]=target;
  if let Some(m)=scored_sustained(w,&p,base){
   let gain=m.score.saturating_sub(current.score);
   total=total.saturating_add(((u64::from(gain)*have as u64)/target as u64)as u32);
  }
 };
 for tree in [18,27,28,29,30,31,32,34,35,36,39,70,71,74,75,76]{
  let have=points[tree];let target=match tree{
   18|70=>if have<10{10}else if have<15{15}else{20},
   27..=31|35=>if have<10{10}else{15},
   _=>10,
  };consider(tree,target);
 }
 // Rows are sorted by source; visit only compounds with offensive leaves.
 let mut previous=0;
 for &(source,_,_)in set_data::OFFENSE_COMPONENTS{
  if source!=previous{consider(usize::from(source),10);previous=source;}
 }
 total
}
