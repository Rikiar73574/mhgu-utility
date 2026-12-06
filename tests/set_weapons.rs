mod set_offense { #[derive(Clone,Copy,Debug)] pub struct Weapon {pub raw:u16,pub affinity:i16,pub kind:u8,pub sharp:[[u8;7];3],pub elements:[(u8,u16);2]} }
mod world {
 pub struct Node {pub entry:u16,pub parent:i32,pub attack:u16,pub kind:u8,pub rarity:u8,pub sharp:[[u8;7];3]}
 pub static TREE:&[Node]=&[
 Node{entry:100,parent:-1,attack:100,kind:0,rarity:1,sharp:[[0;7];3]},
 Node{entry:101,parent:0,attack:200,kind:0,rarity:2,sharp:[[0;7];3]},
 Node{entry:102,parent:1,attack:300,kind:0,rarity:3,sharp:[[0;7];3]},
 Node{entry:103,parent:-1,attack:350,kind:0,rarity:4,sharp:[[0;7];3]},
 Node{entry:104,parent:-1,attack:400,kind:1,rarity:4,sharp:[[0;7];3]},
 Node{entry:105,parent:0,attack:250,kind:0,rarity:3,sharp:[[0;7];3]},
 ];
}
#[path="../mod/src/quest.rs"] mod quest;
mod quest_data {
 pub static POINT_GROUPS:&[super::quest::PointGroup]=&[super::quest::PointGroup{name:"Ore",members:&[(1,1)]}];
 pub static POINT_ALIASES:&[(&str,u16)]=&[("LR Ore Materials",0)];
}
mod weapon_data {
 pub struct Material{pub entry:u16,pub points:bool,pub name:&'static str}
 impl Material{pub fn name(&self)->&'static str{self.name}}
 pub struct Recipe{pub label:&'static str,pub items:&'static[Material]}
 pub struct Weapon{pub stats:&'static[(&'static str,&'static str)],pub recipes:&'static[Recipe]}
 const RAW:&[(&str,&str)]=&[("Affinity","-20%"),("Slots","2")];
 const FIRE:&[(&str,&str)]=&[("Affinity","10%"),("Slots","1"),("Fire","30")];
 pub static WEAPONS:&[Weapon]=&[
 Weapon{stats:RAW,recipes:&[Recipe{label:"Forge",items:&[Material{entry:1,points:false,name:"material"}]}]},
 Weapon{stats:FIRE,recipes:&[Recipe{label:"Upgrade",items:&[Material{entry:100,points:false,name:"material"},Material{entry:2,points:false,name:"material"}]}]},
 Weapon{stats:FIRE,recipes:&[Recipe{label:"Upgrade",items:&[Material{entry:3,points:false,name:"material"}]},Recipe{label:"Forge",items:&[Material{entry:4,points:false,name:"material"}]}]},
 Weapon{stats:&[("Slots","0")],recipes:&[Recipe{label:"Forge",items:&[Material{entry:5,points:false,name:"material"}]},Recipe{label:"Forge alternative",items:&[Material{entry:65535,points:true,name:"LR Ore Materials"}]}]},
 Weapon{stats:RAW,recipes:&[Recipe{label:"Forge",items:&[Material{entry:1,points:false,name:"material"}]}]},
 Weapon{stats:RAW,recipes:&[Recipe{label:"Upgrade",items:&[Material{entry:104,points:false,name:"material"}]}]},
 ];
}
#[path="../mod/src/set_weapons.rs"] mod set_weapons;
use set_weapons::*;
#[test]fn source_routes_include_new_forge_and_require_parent_for_upgrade(){
 let mut p=Pool::new();p.begin(0,0,Some(1),255);
 while !p.tick(|i|match i{1|2=>Some(true),3=>Some(false),_=>None},1){}
 assert_eq!(p.availability(0),Some(true));assert_eq!(p.availability(1),Some(true));
 assert_eq!(p.availability(2),None);assert!(p.nodes().contains(&2));assert!(p.nodes().contains(&3));
 assert!(!p.nodes().contains(&4));assert_eq!(p.availability(5),None);
 let mut q=Pool::new();q.begin(0,0,None,255);while !q.tick(|_|Some(false),8){}
 assert!(q.nodes().is_empty());
}
#[test]fn filter_does_not_remove_parent_needed_for_element_upgrade(){
 let mut p=Pool::new();p.begin(0,27,None,255);while !p.tick(|_|Some(true),3){}
 assert!(!p.nodes().contains(&0));assert!(p.nodes().contains(&1));assert!(p.nodes().contains(&2));
}
#[test]fn exact_context_preserves_negative_affinity_and_rejects_missing_stats(){
 let c=context(0).unwrap();assert_eq!(c.weapon.affinity,-20);assert_eq!(c.slots,2);
 assert!(target_matches(255,&c));assert!(!target_matches(27,&c));
 let c=context(1).unwrap();assert_eq!(c.element,27);assert_eq!(c.weapon.elements[0],(27,30));
 assert!(!target_matches(255,&c));assert!(target_matches(27,&c));assert!(context(3).is_none());
}
#[test]fn candidates_sorted_without_truncation_and_zero_budget_does_not_advance(){
 let mut p=Pool::new();p.begin(0,255,None,255);assert!(!p.tick(|_|Some(true),0));assert!(p.nodes().is_empty());
 while !p.tick(|_|Some(true),2){}
 assert_eq!(p.nodes(),&[5,0]);assert!(!p.overflowed());
}

#[test]fn point_material_aliases_are_resolved_before_source_lookup(){
 let mut p=Pool::new();p.begin(0,0,None,255);while !p.tick(|i|Some(i==quest::POINT_BASE),8){}
 assert_eq!(p.availability(3),Some(true));
}
#[test]fn direct_forge_can_bypass_a_locked_upgrade_parent(){
 let mut p=Pool::new();p.begin(0,0,None,255);while !p.tick(|i|Some(i==4),2){}
 assert_eq!(p.availability(1),Some(false));assert_eq!(p.availability(2),Some(true));
 p.begin(1,0,None,255);while !p.tick(|_|Some(true),2){}
 assert_eq!(p.nodes(),&[4]);
}
#[test]fn raw_includes_status_but_excludes_both_elemental_attributes(){
 let mut c=context(0).unwrap();c.weapon.elements=[(27,30),(28,20)];
 assert!(target_matches(27,&c));assert!(target_matches(28,&c));assert!(!target_matches(255,&c));
 for status in [1,2,3,92]{c.weapon.elements=[(status,25),(0,0)];assert!(target_matches(status,&c));assert!(target_matches(255,&c));}
 c.weapon.elements=[(1,25),(27,20)];assert!(target_matches(1,&c));assert!(target_matches(27,&c));assert!(!target_matches(255,&c));assert!(!target_matches(254,&c));
}
#[test]fn compact_pool_fits_candidate_ids_plus_packed_reachability(){
 let bound=MAX_WEAPONS*2+(world::TREE.len()+3)/4+6*core::mem::size_of::<usize>();
 assert!(core::mem::size_of::<Pool>()<=bound);
}
