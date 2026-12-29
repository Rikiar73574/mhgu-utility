//! Quest-source weapon reachability for the optional joint equipment search.
//! No stock, smithy visibility, remembered recipes, or historical-acquisition
//! bits are consulted. Unknown routes remain explicitly unverified.
use crate::{quest,quest_data,set_offense,weapon_data,world};
pub const MAX_WEAPONS:usize=1200;
const LOCKED:u8=0;
const UNKNOWN:u8=1;
const AVAILABLE:u8=2;

#[derive(Clone,Copy,Debug)]
pub struct Context{pub weapon:set_offense::Weapon,pub slots:u8,pub element:u8,pub status:u8}
fn attribute(key:&str)->Option<u8>{Some(match key{"Fire"=>27,"Water"=>28,"Thunder"=>29,"Ice"=>30,"Dragon"=>31,"Poison"=>1,"Paralysis"=>2,"Sleep"=>3,"Blastblight"=>92,_=>return None})}
/// A numerical context exists only when the source provides exact affinity
/// and slot metadata. Missing facts never become assumed zeroes.
pub fn context(node:usize)->Option<Context>{
 let w=world::TREE.get(node)?;let stats=weapon_data::WEAPONS.get(node)?.stats;
 let affinity=stats.iter().find(|&&(key,_)|key=="Affinity")?.1.trim_end_matches('%').parse::<i16>().ok()?;
 let slots=stats.iter().find(|&&(key,_)|key=="Slots")?.1.parse::<u8>().ok()?;
 if !(-100..=100).contains(&affinity)||slots>3{return None;}
 let(mut elements,mut count,mut element,mut status)=([(0,0);2],0,0,0);
 for &(key,value)in stats{let Some(tree)=attribute(key)else{continue;};let value=value.parse::<u16>().ok()?;
  if value==0{continue;}if count==2{return None;}elements[count]=(tree,value);count+=1;
  if (27..=31).contains(&tree){if element==0{element=tree;}}else if status==0{status=tree;}
 }
 Some(Context{weapon:set_offense::Weapon{raw:w.attack,affinity,kind:w.kind,sharp:w.sharp,elements},slots,element,status})
}
/// Auto includes all attributes. Raw excludes elemental weapons while keeping
/// status weapons; their raw damage can be compared without invented status DPS.
pub fn target_matches(target:u8,c:&Context)->bool{
 match target{0=>true,255=>c.weapon.elements.iter().all(|&(tree,value)|!(27..=31).contains(&tree)||value==0),1|2|3|27..=31|92=>c.weapon.elements.iter().any(|&(tree,value)|tree==target&&value>0),_=>false}
}
fn decode(value:u8)->Option<bool>{match value{AVAILABLE=>Some(true),LOCKED=>Some(false),_=>None}}
fn encode(value:Option<bool>)->u8{match value{Some(true)=>AVAILABLE,Some(false)=>LOCKED,None=>UNKNOWN}}
fn and(a:Option<bool>,b:Option<bool>)->Option<bool>{match(a,b){(Some(false),_)|(_,Some(false))=>Some(false),(Some(true),Some(true))=>Some(true),_=>None}}
fn or(a:Option<bool>,b:Option<bool>)->Option<bool>{match(a,b){(Some(true),_)|(_,Some(true))=>Some(true),(Some(false),Some(false))=>Some(false),_=>None}}

/// Stable node IDs in a bounded pool. Capacity failure is explicit; callers
/// must refuse the search if overflowed(), never report a truncated search.
/// TREE is traversed parent first, including parents excluded by the target.
pub struct Pool{
 reach:[u8;world::TREE.len().div_ceil(4)],nodes:[u16;MAX_WEAPONS],count:usize,
 cursor:usize,kind:u8,target:u8,overflow:bool,
}
impl Pool{
 pub const fn new()->Self{Self{reach:[LOCKED;world::TREE.len().div_ceil(4)],nodes:[0;MAX_WEAPONS],count:0,cursor:0,kind:0,target:0,overflow:false}}
 /// HR/hub are accepted to keep the planning context explicit. Rarity cannot
 /// establish per-level weapon progression, so eligibility uses quest sources.
 pub fn begin(&mut self,kind:u8,target:u8,_hr:Option<u16>,_hub:u8){
  self.reach.fill(LOCKED);self.count=0;self.cursor=0;self.kind=kind;self.target=target;self.overflow=false;
 }
 fn get(&self,node:usize)->u8{(self.reach[node/4]>>((node%4)*2))&3}
 fn set(&mut self,node:usize,value:u8){let shift=(node%4)*2;self.reach[node/4]=(self.reach[node/4]&!(3<<shift))|((value&3)<<shift);}
 pub fn nodes(&self)->&[u16]{&self.nodes[..self.count]}
 pub fn overflowed(&self)->bool{self.overflow}
 /// Unprocessed nodes are unknown, rather than a premature negative result.
 pub fn availability(&self,node:usize)->Option<bool>{if node>=self.cursor{return None;}if node<world::TREE.len(){decode(self.get(node))}else{None}}
 fn recipe(&self,node:usize,r:&weapon_data::Recipe,mut source:impl FnMut(u16)->Option<bool>)->Option<bool>{
  let w=&world::TREE[node];let upgrade=r.label=="Upgrade";
  if !upgrade&&!r.label.starts_with("Forge"){return Some(false);}
  let parent=usize::try_from(w.parent).ok().filter(|&p|p<node&&world::TREE[p].kind==w.kind);
  let mut result=if upgrade{parent.map_or(Some(false),|p|decode(self.get(p)))}else{Some(true)};
  if r.items.is_empty(){return and(result,None);}
  for item in r.items{
   // The tree proves precisely one prerequisite weapon. A foreign weapon
   // ingredient is never mistaken for a farmable material.
   if upgrade&&parent.is_some_and(|p|item.entry==world::TREE[p].entry&&item.entry!=65535){continue;}
   let value=if item.points{
    quest::point_id(item.name(),quest_data::POINT_GROUPS,quest_data::POINT_ALIASES).and_then(&mut source)
   }else if item.entry==65535||world::TREE.iter().any(|w|w.entry==item.entry){None}else{source(item.entry)};
   result=and(result,value);if result==Some(false){break;}
  }result
 }
 fn potential(node:usize)->u32{
  let w=&world::TREE[node];let Some(c)=context(node)else{return u32::from(w.attack)*400;};
  // Ordering only; never removes a lower-potential weapon. Full skill-aware
  // damage is evaluated jointly with armor by the caller.
  u32::from(w.attack)*(400+i32::from(c.weapon.affinity))as u32+u32::from(c.slots)
 }
 pub fn tick(&mut self,mut obtainable:impl FnMut(u16)->Option<bool>,budget:usize)->bool{
  if self.overflow{return true;}
  for _ in 0..budget{
   if self.cursor==world::TREE.len(){return true;}let node=self.cursor;let w=&world::TREE[node];
   let available=if w.kind==self.kind{
    weapon_data::WEAPONS.get(node).map_or(None,|weapon|{
     let mut value=if weapon.recipes.is_empty(){None}else{Some(false)};for r in weapon.recipes{value=or(value,self.recipe(node,r,&mut obtainable));if value==Some(true){break;}}value
    })
   }else{Some(false)};
   self.set(node,encode(available));self.cursor+=1;
   if w.kind!=self.kind||available==Some(false){continue;}
   if self.target!=0&&!context(node).is_some_and(|c|target_matches(self.target,&c)){continue;}
   if self.count==MAX_WEAPONS||node>u16::MAX as usize{self.overflow=true;return true;}
   let potential=Self::potential(node);let mut at=self.count;
   while at>0&&Self::potential(self.nodes[at-1]as usize)<potential{self.nodes[at]=self.nodes[at-1];at-=1;}
   self.nodes[at]=node as u16;self.count+=1;
  }self.cursor==world::TREE.len()
 }
}
#[cfg(test)]mod packed_tests{
 use super::*;
 #[test]fn tri_state_storage_uses_two_bits_per_node(){
  let p=Pool::new();assert_eq!(p.reach.len(),world::TREE.len().div_ceil(4));
 }
}
