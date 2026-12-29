//! Read-only save witness: Rikiar, HR4, 457 charms, SHA256
//! dda0ec1822731eb5a89158610c61c7b10a5060c0359eabdaa056d1c439714332.
//! Selected owned armor box indices: 66,72,77,81,87; charm box index 620.
//! This proves a feasible stronger combination, not optimizer completeness.
#![allow(dead_code)]
#[path="../build/generated/armor_data.rs"]mod armor_data;
#[path="../build/generated/set_data.rs"]mod set_data;
#[path="../build/generated/world.rs"]mod world;
#[path="../build/generated/weapon_data.rs"]mod weapon_data;
#[path="../mod/src/set_efr.rs"]mod set_efr;
#[path="../mod/src/set_offense.rs"]mod set_offense;
#[path="../mod/src/set_unlock.rs"]mod set_unlock;

#[test]
fn owned_hayabusa_tenderizer_charm_combo_beats_attack_only_winner(){
 let owned=[(0,611),(1,264),(2,351),(3,446),(4,298)];
 let mut points=[0i16;206];
 let mut capacities=[0u8;7];
 for (slot,native) in owned{
  let a=armor_data::ARMOR.iter().find(|a|a.slot==slot&&a.native==native).unwrap();
  assert!(a.hunter!=1&&a.gender!=1); // Male blademaster.
  capacities[slot as usize]=a.slots;
  for &(tree,value) in &armor_data::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize]{
   points[set_data::ARMOR_TREES[tree as usize]as usize]+=i16::from(value);
  }
 }
 // Physical charm 621 in one-based equipment-box notation.
 capacities[5]=3;points[71]+=5;points[148]+=1;
 let node=world::TREE.iter().position(|w|w.name=="Hidden Stinger"&&w.level==4).unwrap();
 let w=&world::TREE[node];let stats=weapon_data::WEAPONS[node].stats;
 let affinity=stats.iter().find(|&&(key,_)|key=="Affinity").unwrap().1.trim_end_matches('%').parse().unwrap();
 capacities[6]=stats.iter().find(|&&(key,_)|key=="Slots").unwrap().1.parse().unwrap();
 assert_eq!(capacities,[0,1,1,2,1,3,2]);
 let mut used=[0u8;7];
 // Tenderizer1 in chest/arms/legs; Expert2 in waist/weapon; Attack3 in charm.
 for (gear,native) in [(1,2765),(2,2765),(4,2765),(3,2763),(6,2763),(5,2669)]{
  let d=set_data::DECO.iter().find(|d|d.native==native).unwrap();used[gear]+=d.slots;
  assert!(used[gear]<=capacities[gear]);
  for &(tree,value) in &set_data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize]{points[tree as usize]+=i16::from(value);}
  // Every recipe for these jewels has an unconditional native creation gate.
  struct NoMemory;
  impl set_unlock::Memory for NoMemory{fn word(&self,_:u32)->Option<u32>{panic!("unconditional gate read memory")}fn byte(&self,_:u32)->Option<u8>{panic!("unconditional gate read memory")}}
  for r in &set_data::RECIPES[d.recipe as usize..d.recipe as usize+d.recipe_count as usize]{assert_eq!(r.gate,2);assert_eq!(set_unlock::gate(&NoMemory,0,r.gate),Some(true));}
 }
 assert_eq!(used,capacities);assert_eq!((points[18],points[71],points[70]),(20,10,21));
 let weapon=set_offense::Weapon{raw:w.attack,affinity,kind:w.kind,sharp:w.sharp,elements:[(0,0);2]};
 let peak=set_offense::metrics(weapon,&points).unwrap();let avg=set_offense::sustained(weapon,&points).unwrap();
 let mut old=[0;206];old[18]=20;old[71]=10;
 let old_peak=set_offense::metrics(weapon,&old).unwrap();let old_avg=set_offense::sustained(weapon,&old).unwrap();
 for (actual,expected) in [(peak.weak_raw,313.5),(avg.weak_raw,(10.0*313.5+70.0*285.0)/80.0),(old_peak.weak_raw,300.96),(old_avg.weak_raw,(10.0*300.96+70.0*273.6)/80.0)]{assert!((actual-expected).abs()<0.005,"{actual} != {expected}");}
 assert!(avg.score>old_avg.score);
}
