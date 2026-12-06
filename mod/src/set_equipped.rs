//! Read-only equipped-record evaluation. The runtime record has a four-byte
//! header before the save editor's 36-byte payload (jewels at +10/+12/+14).
use crate::{armor_data as armor,set_data as data,set_skills};
fn half(r:&[u8;44],at:usize)->u16{u16::from_le_bytes([r[at],r[at+1]])}
pub fn points(records:&[[u8;44];7],weapon_slots:u8)->Option<[i16;206]>{
 let mut e=set_skills::Evaluator::new();let mut torso=0;
 for (i,r)in records.iter().enumerate(){
  let ty=half(r,4)&31;let native=half(r,6);if ty==0{continue;}if native==0{return None;}
  let gear=match i{0=>6,1..=5=>i-1,_=>5};let slots;
  if i==0{if !(7..=21).contains(&ty)||ty==12{return None;}slots=weapon_slots;}
  else if i<6{
   if ty as usize!=i{return None;}let a=armor::ARMOR.iter().find(|a|a.slot as usize==gear&&a.native==native)?;slots=a.slots;
   for &(t,p)in &armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize]{let tree=data::ARMOR_TREES[t as usize];e.add(gear,tree,i16::from(p));if gear!=1&&tree==data::TORSO_UP&&p>0{torso+=1;}}
  }else{
   if ty!=6||r[20]>3{return None;}slots=r[20];
   for k in 0..2{let tree=r[16+k];let p=r[18+k]as i8;if tree>205||tree==0&&p!=0{return None;}if tree!=0{e.add(gear,tree,i16::from(p));}}
  }
  let mut used=0;for at in [10,12,14]{let id=half(r,at);if id==0{continue;}let d=data::DECO.iter().find(|d|d.native==id)?;used+=d.slots;if used>slots{return None;}for &(tree,p)in &data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize]{e.add(gear,tree,i16::from(p));}}
 }
 e.set_torso_count(torso);Some(e.finish().points)
}
#[cfg(target_arch="arm")]
pub fn current(w:crate::set_offense::Weapon,slots:u8)->Option<crate::set_offense::Metrics>{
 let records=crate::set_player::equipped_records()?;crate::set_offense::metrics(w,&points(&records,slots)?)
}
