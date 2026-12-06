//! Production adapter exercised against deterministic progression/player catalogs.
#![allow(dead_code)]
#[path="../mod/src/set_solver.rs"]mod set_solver;
#[path="../mod/src/set_skills.rs"]mod set_skills;
#[path="../mod/src/set_focus.rs"]mod set_focus;
#[path="../mod/src/set_builder.rs"]mod set_builder;
#[path="../mod/src/set_efr.rs"]mod set_efr;
#[path="../mod/src/set_offense.rs"]mod set_offense;
#[derive(Default)]pub struct Ui{tab:usize,builder:bool,selected:usize,len:usize,detail:usize,dirty:bool,count:usize,results:[u16;8]}
fn enter(_: &mut Ui,_:usize){}
fn enter_weapon(u: &mut Ui,node:usize){u.detail=node;}
mod input{pub fn close(){}}
mod catalog{pub const ENTRIES:[u8;0]=[];}
mod wishlist{pub const ARMOR_BASE:usize=0;pub fn contains(_:usize,_:usize)->bool{false}pub fn toggle(_:usize,_:usize){}pub fn failed()->bool{false}}
mod set_unlock{pub static UNKNOWN:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);pub fn begin()->bool{true}pub static READY:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);pub fn ready()->bool{READY.load(std::sync::atomic::Ordering::Relaxed)}pub fn tick()->bool{true}pub fn armor(_:&crate::armor_data::Armor)->Option<bool>{Some(true)}pub fn decoration(_:u16)->Option<bool>{if UNKNOWN.load(std::sync::atomic::Ordering::Relaxed){None}else{Some(true)}}}
mod armor_data{
 pub struct Armor{pub native:u16,pub slot:u8,pub hunter:u8,pub gender:u8,pub slots:u8,pub skill:u16,pub skill_count:u8,pub defense:u16}
 pub static ARMOR:[Armor;6]=[Armor{native:0,slot:0,hunter:2,gender:2,slots:3,skill:0,skill_count:2,defense:10},
Armor{native:1,slot:1,hunter:2,gender:2,slots:0,skill:0,skill_count:0,defense:10},
Armor{native:2,slot:2,hunter:2,gender:2,slots:0,skill:0,skill_count:0,defense:10},
Armor{native:3,slot:3,hunter:2,gender:2,slots:0,skill:0,skill_count:0,defense:10},
Armor{native:4,slot:4,hunter:2,gender:2,slots:0,skill:0,skill_count:0,defense:10},
Armor{native:5,slot:0,hunter:2,gender:2,slots:3,skill:2,skill_count:2,defense:10}];
 pub const SKILLS:[(u8,i8);4]=[(0,10),(1,6),(0,20),(1,6)];
}
mod set_data{
 pub const OFFENSE_COMPONENTS:&[(u8,u8,i8)]=&[];pub const KNOWN_COMPOUND_TREES:&[u8]=&[];
 pub const SKILL_PLUS:u8=204;pub const TALISMAN_BOOST:u8=205;pub const TORSO_UP:u8=203;
 pub const ARMOR_TREES:[u8;2]=[1,2];
 pub struct Activation{pub tree:u8,pub points:i8,pub name:&'static str}
 pub const ACTIVATIONS:[Activation;7]=[
  Activation{tree:1,points:10,name:"Attack S"},Activation{tree:1,points:15,name:"Attack M"},Activation{tree:1,points:20,name:"Attack L"},
  Activation{tree:2,points:10,name:"Defense S"},Activation{tree:2,points:15,name:"Defense M"},Activation{tree:2,points:20,name:"Defense L"},Activation{tree:3,points:-10,name:"Penalty"}];
 pub struct Deco{pub native:u16,pub slots:u8,pub skill:u16,pub skill_count:u8,pub entry:u16}
 pub const DECO:[Deco;5]=[
  Deco{native:0,slots:1,skill:0,skill_count:1,entry:0},Deco{native:1,slots:1,skill:1,skill_count:1,entry:1},
  Deco{native:2,slots:1,skill:2,skill_count:1,entry:2},Deco{native:3,slots:1,skill:3,skill_count:2,entry:3},Deco{native:4,slots:1,skill:5,skill_count:2,entry:4}];
 pub const POINTS:[(u8,i8);7]=[(4,1),(2,2),(1,5),(1,-20),(2,10),(2,10),(3,-10)];
}
mod set_player{
 pub const MAX_EQUIPMENT:usize=2;
 #[derive(Clone,Copy)]pub struct Skill{pub tree:u8,pub points:i8}
 #[derive(Clone,Copy)]pub struct Charm{pub slots:u8,pub skills:[Skill;2]}
 #[derive(Clone,Copy)]pub struct Owned{pub slot:u8,pub native:u16}
 #[derive(Clone,Copy)]pub struct Snapshot{pub hunter:Option<u8>,pub gender:Option<u8>,pub weapon_slots:Option<u8>,pub owned_count:usize,pub owned:[Owned;0],pub charm_count:usize,pub charms:[Charm;2]}
 pub fn refresh()->bool{true}
 pub static MOVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
 pub fn snapshot()->&'static Snapshot{if MOVED.load(std::sync::atomic::Ordering::Relaxed){&MOVED_DATA}else{&DATA}}
 static MOVED_DATA:Snapshot=Snapshot{weapon_slots:Some(3),..DATA};
 static DATA:Snapshot=Snapshot{hunter:Some(0),gender:Some(0),weapon_slots:Some(0),owned_count:0,owned:[],charm_count:2,charms:[
  Charm{slots:0,skills:[Skill{tree:4,points:1};2]},Charm{slots:1,skills:[Skill{tree:2,points:4},Skill{tree:0,points:0}]}]};
}
#[test]
fn production_adapter_fills_spare_slots_keeps_goals_charms_and_exposes_l3(){
 let mut ui=Ui::default();set_builder::open(&mut ui);set_builder::toggle(0);set_builder::start();
 // Do not expose an undecorated result that browsing would freeze mid-refinement.
 for _ in 0..1000{set_builder::tick();if set_builder::state().status=="Refining decorations for this build..."{break;}}
 assert_eq!(set_builder::state().status,"Refining decorations for this build...");
 assert_eq!(set_builder::state().count,0);
 for _ in 0..20_000{set_builder::tick();if matches!(set_builder::state().phase,set_builder::Phase::Complete){break;}}
 let s=set_builder::state();assert!(matches!(s.phase,set_builder::Phase::Complete));assert!(s.count>=3);
 set_builder::tick_with_clock(0.0,||panic!("complete search read clock"));
 // This checks actual adapter quality, native evaluation and result retention.
 let mut saw_bonus=false;let mut saw_late_charm=false;let mut saw_upgrade=false;let mut previous=usize::MAX;
 for result in 0..s.count{set_builder::select_result(result);set_builder::refresh_summary();let s=set_builder::state();let r=s.results[s.result].unwrap();
  assert!(s.totals.points[1]>=10);assert!(s.totals.points[3]>-10);
  assert!(s.active_count<=previous,"results must always rank by most active skills");previous=s.active_count;
  saw_bonus|=s.totals.points[2]>=10;saw_upgrade|=s.totals.points[1]>=15;saw_late_charm|=r.charm==2;
  let(c,u)=set_builder::slots();assert!((0..7).all(|i|u[i]<=c[i]));
 }
 // Every published jewel must support a reached tier, not just partial points.
 for result in 0..set_builder::state().count{
  let r=set_builder::state().results[result].unwrap();
  let signature=|r:&set_solver::Solution|{
   let mut totals=[0i16;206];
   for slot in 0..5{let a=&armor_data::ARMOR.iter().filter(|a|a.slot as usize==slot).nth(r.armor[slot]as usize).unwrap();for &(tree,p)in &armor_data::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize]{totals[set_data::ARMOR_TREES[tree as usize]as usize]+=i16::from(p);}}
   if r.charm>0{for sk in set_player::snapshot().charms[r.charm as usize-1].skills{totals[sk.tree as usize]+=i16::from(sk.points);}}
   for place in &r.jewels[..r.jewel_count as usize]{let d=&set_data::DECO[set_builder::jewel_id(place.jewel as usize)];for &(tree,p)in &set_data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize]{totals[tree as usize]+=i16::from(p);}}
   set_skills::skill_signature(&totals,set_data::ACTIVATIONS.iter().map(|a|(a.tree,a.points)))
  };
  for at in 0..r.jewel_count as usize{let mut removed=r;let n=removed.jewel_count as usize;removed.jewels.copy_within(at+1..n,at);removed.jewel_count-=1;assert_ne!(signature(&r),signature(&removed),"inert jewel published: {:?}",r);}
 }
 assert!(saw_bonus&&saw_upgrade&&saw_late_charm);
 // Requesting both small tiers also accepts medium/large activations.
 set_builder::toggle(3);set_builder::start();
 for _ in 0..20_000{set_builder::tick();if matches!(set_builder::state().phase,set_builder::Phase::Complete){break;}}
 assert!(set_builder::state().count>0);
 for result in 0..set_builder::state().count{set_builder::select_result(result);set_builder::refresh_summary();let s=set_builder::state();assert!(s.totals.points[1]>=10&&s.totals.points[2]>=10);}
 set_builder::select_result(0);set_builder::input(&mut ui,1<<4);assert!(set_builder::state().skills);
 // A requested Attack L is already intrinsic on head candidate 1. Decorations
 // must still activate Defense using its spare slots, without weakening Attack.
 set_builder::toggle(3);set_builder::toggle(2);set_builder::start();
 for _ in 0..20_000{set_builder::tick();if matches!(set_builder::state().phase,set_builder::Phase::Complete){break;}}
 let mut intrinsic=false;
 for result in 0..set_builder::state().count{
  set_builder::select_result(result);set_builder::refresh_summary();let s=set_builder::state();let r=s.results[s.result].unwrap();
  if r.armor[0]==1 {intrinsic=true;assert!(s.totals.points[1]>=20);assert!(s.totals.points[2]>=10,"spare jewels must activate another skill");assert!(r.jewel_count>0);}
 }
 assert!(intrinsic,"intrinsic Attack L fixture must be searched");
 // Missing source proof is labelled unknown, not locked. A stronger marked
 // result must remain eligible instead of silently keeping every socket empty.
 set_unlock::UNKNOWN.store(true,std::sync::atomic::Ordering::Relaxed);set_builder::start();
 for _ in 0..20_000{set_builder::tick();if matches!(set_builder::state().phase,set_builder::Phase::Complete){break;}}
 let i=(0..set_builder::state().count).find(|&i|{let r=set_builder::state().results[i].unwrap();r.armor[0]==1&&r.jewel_count>0}).unwrap();
 set_builder::select_result(i);set_builder::refresh_summary();
 let s=set_builder::state();assert!(s.totals.points[1]>=20);
 assert!(s.totals.points[2]>=10,"unknown-source jewels must still be tried and labelled");
 assert!(set_builder::unverified());
 // The adapter uses elapsed time, never an arbitrary DFS step count.
 set_builder::start();
 for _ in 0..100 {set_builder::tick_at(100.0);if set_builder::state().phase==set_builder::Phase::Searching{break;}}
 set_builder::tick_at(100.0);
 assert!(set_builder::state().phase==set_builder::Phase::Searching);
 set_builder::tick_at(160.0);
 assert!(set_builder::state().phase==set_builder::Phase::Paused);
 assert_eq!(set_builder::state().search.elapsed,60.0);
 assert!(set_builder::state().status.starts_with("60-second search finished"));
 let mut visited=set_builder::state().visited;set_builder::tick_at(200.0);assert_eq!(set_builder::state().visited,visited);
 // An explicit resume gives the user a fresh bounded search window.
 set_builder::run_toggle();set_builder::tick_at(200.0);visited=set_builder::state().visited;
 assert_eq!(set_builder::state().search.elapsed,0.0);
 set_builder::tick_at(260.0);assert!(set_builder::state().phase==set_builder::Phase::Paused);assert_eq!(set_builder::state().visited,visited);

 // Help preserves caller context and clamps scrolling, including invalid IDs.
 set_builder::show_skills();set_builder::show_effect(2);
 assert_eq!(set_builder::state().effect,Some(2));
 set_builder::effect_lines(40);let mut ui=Ui::default();
 set_builder::input(&mut ui,1<<14);assert_eq!(set_builder::state().effect_line,16);
 set_builder::page(&mut ui,true);assert_eq!(set_builder::state().effect_line,24);
 set_builder::input(&mut ui,1<<15);assert_eq!(set_builder::state().effect_line,24);
 set_builder::effect_lines(1);assert_eq!(set_builder::state().effect_line,0);
 set_builder::back(&mut ui);assert_eq!(set_builder::state().effect,None);assert!(set_builder::state().skills);
 set_builder::show_effect(usize::MAX);assert_eq!(set_builder::state().effect,None);
 set_builder::back(&mut ui);assert!(!set_builder::state().skills);

 // Browsing keeps preparation running; only an explicit pause stops it.
 set_builder::start();assert!(set_builder::state().phase==set_builder::Phase::Preparing);set_builder::browse();assert!(set_builder::state().phase==set_builder::Phase::Preparing);set_builder::pause();assert!(set_builder::state().phase==set_builder::Phase::Paused);
 set_builder::run_toggle();for _ in 0..20_000{set_builder::tick();if set_builder::state().phase==set_builder::Phase::Complete{break;}}
 assert!(set_builder::state().count>0);set_builder::select_result(0);assert_eq!(set_builder::slots().0[6],0);
 // A later equipment/settings change cannot retroactively alter a retained build.
 set_player::MOVED.store(true,std::sync::atomic::Ordering::Relaxed);assert_eq!(set_builder::slots().0[6],0);

 // With no mandatory skill, still search, refine jewels and rank valid loadouts.
 let goals=set_builder::state().goals;let n=set_builder::state().goal_count;
 for &g in &goals[..n]{set_builder::toggle(g);}
 assert_eq!(set_builder::state().goal_count,0);set_builder::start();
 assert!(set_builder::state().phase==set_builder::Phase::Preparing);
 for _ in 0..30_000{set_builder::tick();if matches!(set_builder::state().phase,set_builder::Phase::Complete){break;}}
 assert!(set_builder::state().count>0);
 let mut decorated=false;
 for result in 0..set_builder::state().count{set_builder::select_result(result);set_builder::refresh_summary();let s=set_builder::state();let(capacity,used)=set_builder::slots();assert!((0..7).all(|i|used[i]<=capacity[i]));decorated|=s.results[result].unwrap().jewel_count>0;assert!(s.active_count>0);}
 assert!(decorated,"unconstrained searches must still try useful jewels");
 // Hidden and terminal adapter states never start a scheduling window.
 set_builder::open(&mut ui);set_builder::tick_with_clock(0.0,||panic!("hidden search read clock"));
 set_builder::start();set_builder::pause();set_builder::tick_with_clock(0.0,||panic!("paused search read clock"));
 set_builder::start();set_unlock::READY.store(false,std::sync::atomic::Ordering::Relaxed);
 set_builder::tick_with_clock(0.0,||panic!("unavailable search read clock"));
 assert!(set_builder::state().phase==set_builder::Phase::Unavailable);
 assert_eq!(set_builder::state().count,0);
 set_unlock::READY.store(true,std::sync::atomic::Ordering::Relaxed);


}

#[test]
fn cooperative_batch_deadline_and_terminal_guards(){
 #[derive(Default)]struct Work{active:bool,slices:usize,stop_at:usize,progress:bool}
 let active=|w:&Work|w.active;
 let step=|w:&mut Work|{w.slices+=1;if w.slices==w.stop_at{w.active=false;}w.progress};
 let mut reads=0;
 let mut clock=||{reads+=1;0};
 let mut w=Work::default();set_builder::run_slices(&mut w,&mut clock,active,step);
 assert_eq!(w.slices,0);assert_eq!(reads,0,"terminal work must not read scheduling clock");
 let mut w=Work{active:true,progress:true,..Work::default()};
 set_builder::run_slices(&mut w,||0,active,step);assert_eq!(w.slices,8,"frozen clock must be capped");
 let mut ticks=[100,101,99].into_iter();let mut w=Work{active:true,progress:true,..Work::default()};
 set_builder::run_slices(&mut w,||ticks.next().unwrap(),active,step);assert_eq!(w.slices,2,"backwards clock ends batch");
 let mut ticks=[100,10_100,20_100].into_iter();let mut w=Work{active:true,progress:true,..Work::default()};
 set_builder::run_slices(&mut w,||ticks.next().unwrap(),active,step);assert_eq!(w.slices,2,"stop after first slice crossing deadline");
 let mut ticks=[0,19_200].into_iter();let mut w=Work{active:true,progress:true,..Work::default()};
 set_builder::run_slices(&mut w,||ticks.next().unwrap(),active,step);assert_eq!(w.slices,1,"deadline is inclusive");
 let mut w=Work{active:true,stop_at:1,progress:true,..Work::default()};let mut reads=0;
 set_builder::run_slices(&mut w,||{reads+=1;0},active,step);assert_eq!(w.slices,1);assert_eq!(reads,1,"terminal transition stops immediately");
 let mut w=Work{active:true,..Work::default()};
 set_builder::run_slices(&mut w,||0,active,step);assert_eq!(w.slices,1,"no progress must end batch");
}
