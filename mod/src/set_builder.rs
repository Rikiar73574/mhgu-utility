//! Set Builder adapter: read-only progression/equipment, resumable search and wishlist.
use core::cell::UnsafeCell;
use crate::{armor_data as armor,set_data as data,set_solver as solver,set_player as player,set_skills as skills,Ui};
use crate::set_solver::Catalog as _;
pub const LIMIT:usize=24;
// Keep replacement builds outside the solver's ranked prefix.
const PAGES:usize=LIMIT*2;
struct Replacements{task:usize,index:usize,best:Option<solver::Solution>,count:usize,parents:[usize;LIMIT]}
impl Replacements{
 const fn new()->Self{Self{task:0,index:0,best:None,count:0,parents:[0;LIMIT]}}
}
const NO_WEAPON:u16=u16::MAX;
#[cfg(target_arch="arm")]
const JOINT_CAPACITY:usize=crate::set_weapons::MAX_WEAPONS+1;
// Only undecorated coordinate incumbents and their cursors are retained for
// every weapon. Armor/charm/jewel catalog indices stay fixed for the search.
#[cfg(target_arch="arm")]
#[derive(Clone,Copy)]
struct JointTrack{armor:[u16;5],charm:u16,charm_index:u16,charm_seeds:[u16;4],refine:u8,index:u16,group:u8,passes:u8,phase:u8}
#[cfg(target_arch="arm")]
impl JointTrack{const fn new()->Self{Self{armor:[0;5],charm:0,charm_index:0,charm_seeds:[NO_WEAPON;4],refine:0,index:0,group:0,passes:0,phase:0}}}

#[cfg(target_arch="arm")]
struct JointSeed{started:bool,done:bool,task:u8,node:u16,until:f64,task_until:f64,solution:Option<solver::Solution>,spread:usize}
#[cfg(target_arch="arm")]
impl JointSeed{const fn new()->Self{Self{started:false,done:false,task:0,node:NO_WEAPON,until:0.0,task_until:0.0,solution:None,spread:0}}}

#[derive(Clone,Copy,PartialEq,Eq)]pub enum Phase{Choose,Preparing,Searching,Paused,Complete,Unavailable}
struct Opening{candidate:solver::Solution,score:[u32;13],group:usize,index:usize,pass:u8,changed:bool}
pub struct State{
 pub result_weapons:[u16;PAGES],pub joint:bool,joint_target:u8,
 #[cfg(target_arch="arm")]joint_seed:JointSeed,
 actual_equipped_weapon:Option<(usize,u8,u8,u8)>,search_weapon:Option<usize>,cached_weapon:u16,
 #[cfg(target_arch="arm")]weapon_pool:crate::set_weapons::Pool,
 #[cfg(target_arch="arm")]joint_nodes:[u16;JOINT_CAPACITY],
 #[cfg(target_arch="arm")]joint_tracks:[JointTrack;JOINT_CAPACITY],
 #[cfg(target_arch="arm")]joint_count:usize,
 #[cfg(target_arch="arm")]joint_scan:usize,
 #[cfg(target_arch="arm")]joint_cursor:usize,
 #[cfg(target_arch="arm")]joint_first:usize,
 #[cfg(target_arch="arm")]joint_ready:bool,
 #[cfg(target_arch="arm")]joint_work:u64,
 #[cfg(target_arch="arm")]joint_required:[Option<solver::Solution>;4],

 pub phase:Phase,pub status:&'static str,pub goals:[usize;6],pub goal_count:usize,pub show_results:bool,
 pub wish_report:Option<(u8,u8,u8,bool)>,pub result:usize,pub piece:usize,pub jewels:bool,pub jewel_row:usize,pub results:[Option<solver::Solution>;PAGES],pub count:usize,pub visited:u64,
 pub effect:Option<usize>,pub effect_line:usize,pub effect_lines:usize,pub skills:bool,pub skill_row:usize,pub skill_rows:[u8;206],pub skill_count:usize,pub active_count:usize,pub totals:skills::Totals,
 pub offense:Option<crate::set_offense::Weapon>,pub equipped_metrics:Option<crate::set_offense::Metrics>,pub equipped_average:Option<crate::set_offense::Metrics>,pub damage_focuses:usize,seed_stage:u8,seed_i:usize,seed_j:usize,seed_k:usize,seed_singles:usize,seed_ids:[u16;32],seed_count:usize,pub priority:Option<skills::PriorityProfile>,cached:Option<solver::Solution>,ranks:[[u32;12];LIMIT],pub search:skills::SearchBudget,
 focus:Option<usize>,focus_extra:Option<usize>,focus_third:Option<usize>,focus_fourth:Option<usize>,focus_mask:crate::set_focus::Mask,focus_targets:[(u16,u16,u16,u16,u16,u16);data::ACTIVATIONS.len()],focus_scan:usize,focus_count:usize,focus_task:usize,focus_found:u8,
 replacements:Replacements,
 pub equipped_weapon:Option<(usize,u8,u8,u8)>,pub weapon_slots:u8,pub owned_only:bool,owned_seed:bool,verified_seed:bool,available_jewel_count:usize,bootstrapping:bool,opening:Option<Opening>,opening_variants:[Option<solver::Solution>;4],opening_variant:usize,view_pinned:bool,owned_started:f64,available_count:[u16;5],pub progress:usize,pub armor_count:[u16;5],pub jewel_count:usize,
 charm_ids:[u16;player::MAX_EQUIPMENT],charm_count:usize,armor_ids:[[u16;1200];5],jewel_ids:[u16;256],owned:[u32;player::MAX_EQUIPMENT],owned_count:usize,
 solver:Option<solver::Solver>,bonus:Option<solver::DecorationRefiner>,bonus_penalties:u32,
}
struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}
impl State{const fn new()->Self{State{
 result_weapons:[NO_WEAPON;PAGES],joint:false,joint_target:255,
 #[cfg(target_arch="arm")]joint_seed:JointSeed::new(),actual_equipped_weapon:None,search_weapon:None,cached_weapon:NO_WEAPON,
 #[cfg(target_arch="arm")]weapon_pool:crate::set_weapons::Pool::new(),
 #[cfg(target_arch="arm")]joint_nodes:[NO_WEAPON;JOINT_CAPACITY],
 #[cfg(target_arch="arm")]joint_tracks:[JointTrack::new();JOINT_CAPACITY],
 #[cfg(target_arch="arm")]joint_count:0,
 #[cfg(target_arch="arm")]joint_scan:0,
 #[cfg(target_arch="arm")]joint_cursor:0,
 #[cfg(target_arch="arm")]joint_first:0,
 #[cfg(target_arch="arm")]joint_ready:false,
 #[cfg(target_arch="arm")]joint_work:0,
 #[cfg(target_arch="arm")]joint_required:[None;4],
 replacements:Replacements::new(),phase:Phase::Choose,status:"Search by weapon and priorities, or choose optional required skills.",goals:[usize::MAX;6],goal_count:0,show_results:false,wish_report:None,result:0,piece:0,jewels:false,jewel_row:0,results:[None;PAGES],count:0,visited:0,effect:None,effect_line:0,effect_lines:0,skills:false,skill_row:0,skill_rows:[0;206],skill_count:0,active_count:0,totals:skills::Totals{points:[0;206],present:[false;206]},offense:None,equipped_metrics:None,equipped_average:None,damage_focuses:0,seed_stage:0,seed_i:0,seed_j:1,seed_k:2,seed_singles:0,seed_ids:[0;32],seed_count:0,priority:None,cached:None,ranks:[[u32::MAX;12];LIMIT],search:skills::SearchBudget::new(),focus:None,focus_extra:None,focus_third:None,focus_fourth:None,focus_mask:crate::set_focus::Mask::new(),focus_targets:[(0,u16::MAX,u16::MAX,u16::MAX,0,0);data::ACTIVATIONS.len()],focus_scan:0,focus_count:0,focus_task:0,focus_found:0,equipped_weapon:None,weapon_slots:0,owned_only:false,owned_seed:false,verified_seed:false,available_jewel_count:0,bootstrapping:false,opening:None,opening_variants:[None;4],opening_variant:0,view_pinned:false,owned_started:0.0,available_count:[0;5],progress:0,armor_count:[0;5],jewel_count:0,charm_ids:[0;player::MAX_EQUIPMENT],charm_count:0,armor_ids:[[0;1200];5],jewel_ids:[0;256],owned:[0;player::MAX_EQUIPMENT],owned_count:0,solver:None,bonus:None,bonus_penalties:0}}}
static STATE:Local=Local(UnsafeCell::new(State::new()));
pub fn state()->&'static State{unsafe{&*STATE.0.get()}}
fn mutable()->&'static mut State{unsafe{&mut*STATE.0.get()}}
pub fn open(u:&mut Ui){u.tab=5;u.builder=true;u.selected=0;u.len=0;u.detail=usize::MAX;u.dirty=true;let s=mutable();s.show_results=false;s.effect=None;capture(s);}
fn capture(s:&mut State)->bool{
 s.replacements=Replacements::new();s.available_count=[0;5];
 s.joint=false;s.result_weapons.fill(NO_WEAPON);s.cached_weapon=NO_WEAPON;s.search_weapon=None;s.actual_equipped_weapon=None;s.wish_report=None;s.equipped_metrics=None;s.equipped_average=None;s.owned_seed=false;s.verified_seed=false;s.available_jewel_count=0;s.bootstrapping=false;s.opening=None;s.opening_variants.fill(None);s.opening_variant=0;s.view_pinned=false;s.owned_started=0.0;s.offense=None;s.damage_focuses=0;s.focus=None;s.focus_extra=None;s.focus_third=None;s.focus_fourth=None;s.focus_count=0;s.focus_task=0;s.owned_count=0;s.count=0;s.results.fill(None);s.cached=None;s.solver=None;s.bonus=None;
 if !player::refresh(){s.phase=Phase::Unavailable;s.status="Character equipment is unavailable. Open this in town as a hunter.";return false;}
 let p=player::snapshot();#[cfg(target_arch="arm")]let prepared={s.weapon_slots=crate::set_workbench::slots();let prefs=crate::set_saved::preferences();s.priority=Some(crate::set_workbench::profile());s.owned_only=prefs.owned_only;if prefs.village==255&&prefs.hub==255{crate::set_unlock::begin()}else{crate::set_unlock::begin_plan(prefs.village,prefs.hub)}};
 #[cfg(not(target_arch="arm"))]let prepared={s.weapon_slots=p.weapon_slots.unwrap_or(0);crate::set_unlock::begin()};
 if p.hunter.is_none()||p.gender.is_none()||p.weapon_slots.is_none()||!prepared{s.phase=Phase::Unavailable;s.status="This game build cannot verify equipment availability.";return false;}
 #[cfg(target_arch="arm")]{s.equipped_weapon=player::equipped_weapon_node(p).map(|node|(node,p.element.unwrap_or(0),p.status_element.unwrap_or(0),p.weapon_slots.unwrap_or(0)));}
 #[cfg(target_arch="arm")]{
  s.actual_equipped_weapon=s.equipped_weapon;s.search_weapon=s.equipped_weapon.map(|w|w.0);
  capture_offense(s);let equipped_points=player::equipped_records().and_then(|records|crate::set_equipped::points(&records,s.weapon_slots));s.equipped_metrics=s.offense.and_then(|w|equipped_points.as_ref().and_then(|points|crate::set_offense::metrics(w,points)));s.equipped_average=s.offense.and_then(|w|equipped_points.as_ref().and_then(|points|crate::set_offense::sustained(w,points)));
  let prefs=crate::set_saved::preferences();s.joint=prefs.suggest_weapons;
  if s.joint{
   s.joint_target=if prefs.weapon_target==0{p.element.filter(|t|(27..=31).contains(t)).or(p.status_element.filter(|t|matches!(*t,1..=3|92))).unwrap_or(255)}else{prefs.weapon_target};
   s.weapon_pool.begin(p.weapon_type.unwrap_or(14),s.joint_target,p.hr,prefs.hub);
   s.joint_seed=JointSeed::new();s.joint_count=0;s.joint_scan=0;s.joint_cursor=0;s.joint_first=0;s.joint_ready=false;s.joint_work=0;s.joint_required.fill(None);s.joint_tracks.fill(JointTrack::new());
  }
 }
 prepare_charms(s);s.owned_count=p.owned_count;for(i,a)in p.owned[..p.owned_count].iter().enumerate(){s.owned[i]=((a.slot as u32)<<16)|u32::from(a.native);}s.owned[..s.owned_count].sort_unstable();s.phase=Phase::Choose;s.status="Checks every owned charm. Crafting materials do not limit results.";true
}
#[cfg(target_arch="arm")]
fn capture_offense(s:&mut State){
 s.offense=None;let Some((node,element,status,slots))=s.equipped_weapon else{return;};let Some(profile)=s.priority else{return;};let w=&crate::world::TREE[node];if w.kind!=profile.weapon||element!=profile.element||status!=profile.status||slots!=s.weapon_slots{return;}
 let stats=crate::weapon_data::WEAPONS[node].stats;let Some(affinity)=stats.iter().find(|&&(k,_)|k=="Affinity").and_then(|&(_,v)|v.trim_end_matches('%').parse::<i16>().ok())else{return;};let mut elements=[(0,0);2];let mut n=0;
 for &(key,value)in stats{let tree=match key{"Fire"=>27,"Water"=>28,"Thunder"=>29,"Ice"=>30,"Dragon"=>31,"Poison"=>1,"Paralysis"=>2,"Sleep"=>3,"Blastblight"=>92,_=>continue};let Some(amount)=value.parse::<u16>().ok()else{return;};if amount>0&&n<2{elements[n]=(tree,amount);n+=1;}}
 let weapon=crate::set_offense::Weapon{raw:w.attack,affinity,kind:w.kind,sharp:w.sharp,elements};if crate::set_offense::metrics(weapon,&[0;206]).is_some(){s.offense=Some(weapon);}
}
pub fn automatic_damage()->bool{let s=state();s.goal_count==0&&s.offense.is_some()}
fn damage_metrics(s:&State,all:&skills::Totals)->Option<crate::set_offense::Metrics>{crate::set_offense::sustained(s.offense?,&all.points)}
// Relative per-weapon elemental gains are not comparable across weapon bases.
// This ordinal objective uses absolute weak-point indices; status adds no fake DPS.
fn absolute_damage_score(raw:f32,element:Option<f32>)->u32{let v=raw*element.unwrap_or(1.0)*1000.0;if v.is_finite(){(v.max(0.0)+0.5)as u32}else{0}}
fn damage_index(s:&State,all:&skills::Totals,m:crate::set_offense::Metrics)->u32{
 if !s.joint{return m.score;}
 let element=if (27..=31).contains(&s.joint_target){s.offense.and_then(|mut w|{
  // Preserve the equal-blade denominator while excluding other elements from
  // the selected-element objective. Non-element attributes contribute no EFR.
  for(t,n)in &mut w.elements{if *n>0&&*t!=s.joint_target{*t=1;}}
  crate::set_offense::sustained(w,&all.points).map(|v|v.weak_element)
 })}else{None};
 absolute_damage_score(m.weak_raw,element)
}
/// Exact identity of the selected suggestion; no equipment is changed.
pub fn result_weapon_node()->Option<usize>{let s=state();if s.result<pages(s){let node=s.result_weapons[s.result];return (node!=NO_WEAPON).then_some(node as usize);}s.equipped_weapon.map(|w|w.0)}
pub fn actual_weapon_node()->Option<usize>{state().actual_equipped_weapon.map(|w|w.0)}
pub fn weapon_search_progress()->Option<(usize,usize)>{
 #[cfg(target_arch="arm")]{let s=state();if s.joint{return Some((s.joint_first,s.joint_count));}}
 None
}
#[cfg(target_arch="arm")]
fn apply_weapon(s:&mut State,node:usize)->bool{
 let Some(c)=crate::set_weapons::context(node)else{return false;};
 if crate::set_offense::metrics(c.weapon,&[0;206]).is_none(){return false;}
 s.offense=Some(c.weapon);s.weapon_slots=c.slots;s.equipped_weapon=Some((node,c.element,c.status,c.slots));
 if let Some(p)=s.priority.as_mut(){p.weapon=c.weapon.kind;p.element=if (27..=31).contains(&s.joint_target)&&s.joint{ s.joint_target }else{c.element};p.status=if matches!(s.joint_target,1..=3|92)&&s.joint{s.joint_target}else{c.status};}
 true
}
#[cfg(target_arch="arm")]
fn show_result_weapon(s:&mut State){if !s.joint{return;}if s.result<pages(s){let node=s.result_weapons[s.result];if node!=NO_WEAPON{apply_weapon(s,node as usize);}}}
#[cfg(target_arch="arm")]
fn prepare_joint(s:&mut State){
 s.status="Checking quest-obtainable weapons of the equipped type...";
 if !s.weapon_pool.tick(crate::set_unlock::weapon_material,32){return;}
 if s.weapon_pool.overflowed(){s.phase=Phase::Unavailable;s.status="Weapon candidate capacity exceeded; search was not truncated.";return;}
 // Context parsing is also sliced: unsupported or unproven candidates never
 // become advertised craftable suggestions. The matching equipped weapon is
 // already possessed and may serve as an incumbent independently of routes.
 for _ in 0..8{
  let len=s.weapon_pool.nodes().len();
  let node=if s.joint_scan<len{let node=s.weapon_pool.nodes()[s.joint_scan]as usize;s.joint_scan+=1;Some(node)}else if s.joint_scan==len{s.joint_scan+=1;s.actual_equipped_weapon.map(|w|w.0)}else{None};
  let Some(node)=node else{s.joint_ready=true;if s.joint_count==0{s.phase=Phase::Complete;s.status="No verified quest-obtainable weapon with known stats matches this target.";}return;};
  if s.weapon_pool.availability(node)!=Some(true)&&Some(node)!=s.actual_equipped_weapon.map(|w|w.0){continue;}
  let Some(c)=crate::set_weapons::context(node)else{continue;};
  if !crate::set_weapons::target_matches(s.joint_target,&c)||crate::set_offense::metrics(c.weapon,&[0;206]).is_none(){continue;}
  if s.joint_nodes[..s.joint_count].contains(&(node as u16)){continue;}
  s.joint_nodes[s.joint_count]=node as u16;s.joint_count+=1;
 }
}
#[cfg(target_arch="arm")]
fn joint_candidate(s:&State,t:JointTrack)->solver::Solution{
 // A known joint result includes its jewels. Reconstructing only its armor
 // and charm can undo a required activation before the next search pass.
 if let Some(node)=s.search_weapon{for i in 0..s.count{if s.result_weapons[i]==node as u16{if let Some(r)=s.results[i].filter(|r|r.armor==t.armor.map(u32::from)&&r.charm==u32::from(t.charm)){return r;}}}}
 let mut r=solver::Solution{armor:t.armor.map(u32::from),charm:u32::from(t.charm),jewels:[solver::Placement::default();solver::MAX_JEWELS],jewel_count:0,totals:[0;6]};if s.goal_count>0{if let Some(seed)=s.joint_required[s.weapon_slots as usize]{r.jewels=seed.jewels;r.jewel_count=seed.jewel_count;}}r}
#[cfg(target_arch="arm")]
fn next_joint(s:&mut State){s.joint_cursor=(s.joint_cursor+1)%s.joint_count;s.joint_work=0;s.solver=None;s.bonus=None;s.focus=None;s.focus_extra=None;s.focus_third=None;s.focus_fourth=None;s.focus_task=s.focus_count+2;}
#[cfg(target_arch="arm")]
fn joint_slice(s:&mut State){
 if s.joint_count==0{s.phase=Phase::Complete;s.status="No matching weapon candidates.";return;}
 let at=s.joint_cursor;let node=s.joint_nodes[at]as usize;s.search_weapon=Some(node);if !apply_weapon(s,node){next_joint(s);return;}
 // All initial incumbents are visited before deeper work on any one weapon.
 // There is no base-stat shortlist: every eligible node receives real armor
 // and charm work on every sweep, with its own progressive cursor.
 if s.joint_first<s.joint_count{
  s.focus=None;s.focus_extra=None;s.focus_third=None;s.focus_fourth=None;s.focus_task=s.focus_count+2;
  let mut r=joint_candidate(s,s.joint_tracks[at]);if bonus_score(s,&mut r).is_some(){publish_improvement(s,r);s.joint_tracks[at].phase=3;}
  s.joint_first+=1;next_joint(s);s.status="Trying armor and charms for every matching weapon...";return;
 }
 if !s.joint_seed.done{joint_seed_slice(s);return;}
 let mut track=s.joint_tracks[at];
 if track.phase==3{
  // Visit the complete non-dominated owned charm pool before committing a
  // weapon to expensive jewel work. Physical box order must not starve it.
  let mut incumbent=joint_candidate(s,track);let mut best=bonus_score(s,&mut incumbent).map(opening_score);
  let end=(usize::from(track.charm_index)+32).min(s.charm_count);
  for index in usize::from(track.charm_index)..end{
   let mut r=incumbent;r.charm=u32::from(s.charm_ids[index])+1;s.visited+=1;
   if let Some(score)=bonus_score(s,&mut r).map(opening_score){
    // Preserve point/socket tradeoffs: a base-score winner must not erase a
    // weaker charm whose extra socket can complete another skill with jewels.
    let slots=player::snapshot().charms[r.charm as usize-1].slots as usize;
    let old=track.charm_seeds[slots];let mut previous=incumbent;previous.charm=u32::from(old);
    if old==NO_WEAPON||bonus_score(s,&mut previous).map(opening_score).is_none_or(|v|score<v){track.charm_seeds[slots]=r.charm as u16;}
    if best.is_none_or(|old|score<old){best=Some(score);incumbent=r;track.charm=r.charm as u16;}
   }
  }
  track.charm_index=end as u16;if end==s.charm_count{track.phase=2;track.refine=0;}
  if best.is_some(){publish_improvement(s,incumbent);}s.joint_tracks[at]=track;next_joint(s);return;
 }
 if track.phase==0{
  // The hard-goal catalog and query depend on weapon slots, not base
  // attack/affinity. Solve each of the four slot counts once and share that
  // valid seed; every weapon still explores its own armor and decorations.
  if let Some(mut found)=s.joint_required[s.weapon_slots as usize]{if bonus_score(s,&mut found).is_some(){publish_improvement(s,found);track.armor=found.armor.map(|v|v as u16);track.charm=found.charm as u16;track.phase=3;track.index=0;track.group=0;s.joint_tracks[at]=track;next_joint(s);return;}}
  // Required skills may need a combination that a coordinate walk cannot
  // cross. A progressively larger exact-solver visit seeds valid builds;
  // failures remain unfinished work, never evidence of impossibility.
  if !s.focus_mask.ready{let mut mask=core::mem::replace(&mut s.focus_mask,crate::set_focus::Mask::new());let work=mask.tick(&Catalog(s,false),s.goal_count,!negative_goals(s),2048);s.focus_mask=mask;s.visited+=u64::from(work);return;}
  if s.solver.is_none(){s.focus=None;s.focus_extra=None;s.focus_third=None;s.focus_fourth=None;s.focus_task=s.focus_count+2;s.solver=Some(solver::Solver::new(focus_query(s)));}
  let mut engine=s.solver.take().unwrap();let before=engine.work_done;let outcome=engine.tick(&Catalog(s,true),128);s.visited+=engine.work_done-before;s.joint_work+=engine.work_done-before;s.solver=Some(engine);
  if let solver::Tick::Found(mut found)=outcome{
   found.charm=s.focus_mask.index(5,found.charm);
   for k in 0..5{found.armor[k]=s.focus_mask.index(k,found.armor[k]);}for p in &mut found.jewels[..found.jewel_count as usize]{p.jewel=s.focus_mask.index(6,p.jewel);}
   if bonus_score(s,&mut found).is_some(){s.joint_required[s.weapon_slots as usize]=Some(found);publish_improvement(s,found);track.armor=found.armor.map(|v|v as u16);track.charm=found.charm as u16;track.phase=3;track.index=0;track.group=0;s.joint_tracks[at]=track;next_joint(s);return;}
   if let Some(e)=s.solver.as_mut(){e.next_equipment();}
  }
  let limit=131_072u64<<track.passes.min(2);
  if matches!(outcome,solver::Tick::Complete|solver::Tick::InvalidCatalog|solver::Tick::Cancelled)||s.joint_work>=limit{track.passes=track.passes.saturating_add(1);s.joint_tracks[at]=track;next_joint(s);}return;
 }
 if let Some(mut bonus)=s.bonus.take(){
  let before=bonus.work_done;let(found,done)=bonus.tick(s.jewel_count as u32,|j|data::DECO[(s.jewel_ids[j as usize]&0x7fff)as usize].slots,|r|bonus_score(s,r),32);
  s.visited+=bonus.work_done-before;s.joint_work+=bonus.work_done-before;publish_improvement(s,found);
  // Progressive visits prevent a dense jewel catalog from monopolizing the
  // shared budget. A retained decorated incumbent seeds the next visit.
  let leader=s.result_weapons[..s.count].contains(&(node as u16));let limit=if track.passes==0{512}else if leader{4096}else{1024u64<<track.passes.min(2)};
  if done||s.joint_work>=limit{s.joint_tracks[at].phase=if s.joint_tracks[at].refine<4{2}else{1};next_joint(s);}else{s.bonus=Some(bonus);}return;
 }
 if track.phase==2{
  // Finish the first six-group sweep for every seeded weapon before any
  // lengthy refinement. Thereafter spend fuller visits on retained leaders;
  // other weapons still receive progressive armor work and jewel visits.
  if track.passes==1&&s.joint_tracks[..s.joint_count].iter().any(|t|t.phase==1&&t.passes==0){next_joint(s);return;}
  while track.refine<4{
   let charm=track.charm_seeds[3-track.refine as usize];track.refine+=1;s.joint_tracks[at]=track;
   if charm==NO_WEAPON{continue;}let mut seed=joint_candidate(s,track);seed.charm=u32::from(charm);
   let mut key=bonus_score(s,&mut seed).map(|_|rank(s,&seed));
   for i in 0..s.count{if s.result_weapons[i]==node as u16{if let Some(r)=s.results[i].filter(|r|r.charm==u32::from(charm)){let k=rank(s,&r);if key.is_none_or(|old|k<old){seed=r;key=Some(k);}}}}
   if key.is_some(){start_joint_refinement(s,seed);return;}
  }
  let mut seed=joint_candidate(s,track);let mut key=if bonus_score(s,&mut seed).is_some(){Some(rank(s,&seed))}else{None};
  for i in 0..s.count{if s.result_weapons[i]==node as u16{if let Some(r)=s.results[i]{let k=rank(s,&r);if key.is_none_or(|old|k<old){seed=r;key=Some(k);}}}}
  if key.is_some(){start_joint_refinement(s,seed);}else{s.joint_tracks[at].phase=1;next_joint(s);}return;
 }
 let mut incumbent=joint_candidate(s,track);let mut best=bonus_score(s,&mut incumbent).map(opening_score);
 // Interleave eight records from each of the six equipment groups before
 // advancing the catalog offset. A large head catalog must not postpone all
 // chest/arm/waist/leg/charm work or jewels until the shared timer expires.
 let group=track.group as usize;let count=if group<5{usize::from(s.armor_count[group])}else{s.charm_count+1};
 for off in 0..8.min(count){
  let index=(usize::from(track.index)+off)%count;let mut r=incumbent;if group<5{r.armor[group]=index as u32;}else{r.charm=if index==0{0}else{u32::from(s.charm_ids[index-1])+1};}s.visited+=1;
  if let Some(score)=bonus_score(s,&mut r).map(opening_score){if best.is_none_or(|old|score<old){best=Some(score);incumbent=r;track.armor=r.armor.map(|v|v as u16);track.charm=r.charm as u16;}}
 }
 track.group+=1;
 if best.is_some(){publish_improvement(s,incumbent);}
 if track.group==6{
  track.group=0;let largest=s.armor_count.iter().map(|&v|usize::from(v)).max().unwrap_or(1).max(s.charm_count+1);track.index=((usize::from(track.index)+8)%largest)as u16;track.passes=track.passes.saturating_add(1);track.phase=3;track.charm_index=0;track.charm_seeds.fill(NO_WEAPON);
 }
 s.joint_tracks[at]=track;next_joint(s);
}
// A short shared seed pass crosses armor/charm/jewel activation thresholds
// together. Only the seed projection is pruned; broad catalogs remain intact.
#[cfg(target_arch="arm")]
fn joint_seed_next(s:&mut State){s.joint_seed.task+=1;s.joint_seed.task_until=s.search.elapsed+1.25;s.solver=None;s.focus_mask=crate::set_focus::Mask::new();s.focus=None;s.focus_extra=None;s.focus_third=None;s.focus_fourth=None;}
#[cfg(target_arch="arm")]
fn joint_seed_slice(s:&mut State){
 if !s.joint_seed.started{
  let best=s.joint_nodes[..s.joint_count].iter().copied().filter_map(|node|crate::set_weapons::context(node as usize).map(|w|(node,w))).max_by_key(|(_,w)|(w.slots==2,w.slots,crate::set_offense::sustained(w.weapon,&[0;206]).map_or(0,|m|m.score)));
  let Some((node,_))=best else{s.joint_seed.done=true;return;};s.joint_seed.started=true;s.joint_seed.node=node;s.joint_seed.until=s.search.elapsed+12.0;s.joint_seed.task_until=s.search.elapsed+1.25;
 }
 if let Some(found)=s.joint_seed.solution{
  for _ in 0..4{
   if s.joint_seed.spread==s.joint_count{s.joint_seed.solution=None;joint_seed_next(s);return;}
   let at=s.joint_seed.spread;s.joint_seed.spread+=1;let node=s.joint_nodes[at]as usize;
   if !apply_weapon(s,node){continue;}s.search_weapon=Some(node);let mut r=found;
   if bonus_score(s,&mut r).is_none(){continue;}
   let old=joint_candidate(s,s.joint_tracks[at]);let old_points=evaluate(s,&old);let(capacity,used)=slots_for(s,&old);
   let valid=(0..7).all(|i|used[i]<=capacity[i])&&s.goals[..s.goal_count].iter().all(|&id|{let a=&data::ACTIVATIONS[id];let p=old_points.points[a.tree as usize];if a.points>0{p>=i16::from(a.points)}else{p<=i16::from(a.points)}});
   let improve=!valid||s.offense.and_then(|w|crate::set_offense::sustained(w,&old_points.points)).is_none()||rank(s,&r)<rank(s,&old);
   if s.goal_count>0&&s.joint_required[s.weapon_slots as usize].is_none(){s.joint_required[s.weapon_slots as usize]=Some(r);}
   publish_improvement(s,r);
   if improve{let t=&mut s.joint_tracks[at];t.armor=r.armor.map(|v|v as u16);t.charm=r.charm as u16;t.phase=3;t.charm_index=0;t.charm_seeds.fill(NO_WEAPON);t.refine=0;}
  }return;
 }
 if s.search.elapsed>=s.joint_seed.until||s.joint_seed.task>=10{
  s.joint_seed.done=true;s.focus=None;s.focus_extra=None;s.focus_third=None;s.focus_fourth=None;s.focus_task=s.focus_count+2;s.focus_mask=crate::set_focus::Mask::new();s.solver=None;s.bonus=None;return;
 }
 let node=s.joint_seed.node as usize;apply_weapon(s,node);s.search_weapon=Some(node);
 // Native tree IDs select generic damage families, never fixed armor pieces.
 // Element and sharpness alternatives are separate seeds, not fake uptime.
 let e=if(27..=31).contains(&s.joint_target){s.joint_target}else{18};
 let families:[[u8;3];10]=if s.goal_count==0{[[18,70,71],[70,71,75],[18,71,35],[18,71,36],[e,70,71],[70,35,36],[18,70,0],[70,71,0],[18,71,0],[18,35,0]]}else{
  // Requested skills stay in every query. Cross the next useful threshold
  // with armor, charms and jewels together rather than a one-piece walk.
  [[71,0,0],[18,0,0],[36,0,0],[35,0,0],[70,0,0],[75,0,0],[e,0,0],[18,71,0],[71,36,0],[18,35,0]]
 };
 let mut ids:[Option<usize>;3]=[None;3];let mut n=0;
 for tree in families[s.joint_seed.task as usize]{if n+s.goal_count==solver::MAX_GOALS{break;}if tree==0||s.goals[..s.goal_count].iter().any(|&id|data::ACTIVATIONS[id].tree==tree)||ids[..n].iter().flatten().any(|&id|data::ACTIVATIONS[id].tree==tree){continue;}
  if let Some(id)=data::ACTIVATIONS.iter().enumerate().filter(|(_,a)|a.tree==tree&&a.points>0).min_by_key(|(_,a)|if s.goal_count>0{i16::from(a.points)}else{-i16::from(a.points)}).map(|(i,_)|i){ids[n]=Some(id);n+=1;}
 }
 if n==0{joint_seed_next(s);return;}s.focus=ids[0];s.focus_extra=ids[1];s.focus_third=ids[2];s.focus_fourth=None;s.focus_task=0;
 if s.search.elapsed>=s.joint_seed.task_until{joint_seed_next(s);return;}
 if !s.focus_mask.ready{let mut mask=core::mem::replace(&mut s.focus_mask,crate::set_focus::Mask::new());let work=mask.tick(&Catalog(s,false),s.goal_count+n,!negative_goals(s),2048);s.focus_mask=mask;s.visited+=u64::from(work);return;}
 let mut engine=s.solver.take().unwrap_or_else(||solver::Solver::new(focus_query(s)));let before=engine.work_done;let outcome=engine.tick(&Catalog(s,true),256);s.visited+=engine.work_done-before;
 match outcome{
  solver::Tick::Found(mut found)=>{
   found.charm=s.focus_mask.index(5,found.charm);if found.charm>0{found.charm=u32::from(s.charm_ids[found.charm as usize-1])+1;}
   for k in 0..5{found.armor[k]=s.focus_mask.index(k,found.armor[k]);}for p in &mut found.jewels[..found.jewel_count as usize]{p.jewel=s.focus_mask.index(6,p.jewel);}
   if bonus_score(s,&mut found).is_some(){s.joint_seed.solution=Some(found);s.joint_seed.spread=0;}else{joint_seed_next(s);}
  },solver::Tick::Working=>s.solver=Some(engine),_=>joint_seed_next(s),
 }
}
#[cfg(target_arch="arm")]
fn start_joint_refinement(s:&mut State,mut seed:solver::Solution){
 if let Some(score)=bonus_score(s,&mut seed){let(capacity,_)=slots_for(s,&seed);s.bonus=solver::DecorationRefiner::new(seed,capacity,|j|data::DECO[(s.jewel_ids[j as usize]&0x7fff)as usize].slots,score);s.joint_work=0;}
 if s.bonus.is_none(){next_joint(s);}
}
fn damage_leaf(w:crate::set_offense::Weapon,tree:u8)->bool{match tree{18|35|36|70|71|75=>true,27..=31=>w.elements.iter().any(|&(t,v)|t==tree&&v>0),32|74=>w.elements.iter().any(|&(t,v)|(27..=31).contains(&t)&&v>0),39|76=>crate::set_offense::preference(w,tree,10)>0,_=>false}}
fn damage_relevant(w:crate::set_offense::Weapon,tree:u8)->bool{damage_leaf(w,tree)||data::OFFENSE_COMPONENTS.iter().any(|&(source,leaf,_)|source==tree&&damage_leaf(w,leaf))}
fn damage_preference(s:&State,id:usize)->u32{if s.goal_count!=0{return 0;}let Some(w)=s.offense else{return 0;};let a=&data::ACTIVATIONS[id];let mut points=[0;206];points[a.tree as usize]=i16::from(a.points);recommendation_gain(s,w,&points)}
fn priority_key(s:&State,all:&skills::Totals,negative:u32,active:u32,tiers:u32)->[u32;6]{
 let old=s.priority.map_or_else(||{let k=skills::skill_rank(active,negative,tiers);[k[0],k[1],k[2],0,0,0]},|p|p.rank(all,data::ACTIVATIONS.iter().filter(|a|applicable(a.tree)).map(|a|(a.tree,a.points))));
 let Some(m)=damage_metrics(s,all)else{return old;};let damage=damage_index(s,all,m);
 let mut key=s.priority.map_or([u32::MAX-damage,negative,u32::MAX-(m.raw.max(0.0)*1000.0)as u32,old[2],old[3],u32::MAX-active],|p|p.recommendation_rank(all,data::ACTIVATIONS.iter().filter(|a|applicable(a.tree)).map(|a|(a.tree,a.points)),damage));
 if let Some(window)=s.offense.and_then(|w|crate::set_offense::cycle(w,&all.points)){
  // Damage first, then penalties and duration, then the user's skill buckets.
  // Pack bounded contact count with penalties to keep cooperative state small.
  if s.priority.is_some(){key.swap(1,2);}
  key[1]=key[1].saturating_mul(65536).saturating_add(65535-(window.hits as u32).min(65535));
 }
 key
}
// Focused passes compare charms for the current objective. The exhaustive fallback
// still visits every owned charm, including unusual wrapped/negative skill cases.
fn negative_goals(s:&State)->bool{s.goals[..s.goal_count].iter().any(|&i|data::ACTIVATIONS[i].points<0)}
fn prepare_charms(s:&mut State){
 let p=player::snapshot();s.charm_count=0;
 let negative=negative_goals(s);
 if negative{for i in 0..p.charm_count{s.charm_ids[i]=i as u16;}s.charm_count=p.charm_count;}
 else{
  // Only project away unrelated positive points in automatic, fixed-weapon seeds.
  // Keep penalties, special arithmetic, and every charm in the final broad pass.
  let mut relevant=[true;206];
  if let Some(w)=s.offense.filter(|w|!s.joint&&s.goal_count==0&&w.affinity>=0){
   for t in 1..data::TORSO_UP{relevant[t as usize]=damage_relevant(w,t);}
  }
  s.charm_count=skills::charm_frontier(p.charm_count,&mut s.charm_ids,|i|{
   let a=p.charms[i];(a.slots,a.skills.map(|k|if k.points>0&&relevant.get(k.tree as usize)==Some(&false){(0,0)}else{(k.tree,k.points)}))
  });
 }

}
fn owns_in(s:&State,id:usize)->bool{let a=&armor::ARMOR[id];s.owned[..s.owned_count].binary_search(&((a.slot as u32)<<16|u32::from(a.native))).is_ok()}
pub fn owns(id:usize)->bool{owns_in(state(),id)}
pub fn selected(id:usize)->bool{state().goals[..state().goal_count].contains(&id)}
pub fn toggle(id:usize){let Some(a)=data::ACTIVATIONS.get(id)else{return;};let s=mutable();
 if let Some(i)=s.goals[..s.goal_count].iter().position(|&i|data::ACTIVATIONS[i].tree==a.tree){if s.goals[i]==id{s.goals.copy_within(i+1..s.goal_count,i);s.goal_count-=1;}else{s.goals[i]=id;}}
 else if s.goal_count<6{s.goals[s.goal_count]=id;s.goal_count+=1;}
 s.phase=Phase::Choose;
}
pub fn start(){#[cfg(target_arch="arm")]crate::set_workbench::search_started();let s=mutable();if !capture(s){return;}
 s.effect=None;s.skills=false;s.skill_row=0;s.jewels=false;s.jewel_row=0;s.search=skills::SearchBudget::new();s.show_results=true;s.phase=Phase::Preparing;s.progress=0;s.armor_count=[0;5];s.jewel_count=0;s.count=0;s.result=0;s.piece=0;s.visited=0;s.solver=None;s.status="Checking progression availability (not crafting stock)...";
}
pub fn back(u:&mut Ui){let s=mutable();if s.effect.take().is_some(){return;}#[cfg(target_arch="arm")]if crate::set_workbench::back(u){return;}if s.skills{s.skills=false;return;}if s.jewels{s.jewels=false;return;}if s.show_results{s.show_results=false;if matches!(s.phase,Phase::Preparing|Phase::Searching){s.phase=Phase::Paused;}u.selected=0;u.dirty=true;}else{#[cfg(target_arch="arm")]crate::set_workbench::leave(u);#[cfg(not(target_arch="arm"))]{u.builder=false;u.tab=0;u.dirty=true;}}}
pub fn run_toggle(){let s=mutable();s.show_results=true;match s.phase{Phase::Searching|Phase::Preparing=>{s.phase=Phase::Paused;s.status="Search paused. Y resumes.";},Phase::Paused=>{if s.result>=s.count&&s.result<pages(s){s.result=s.replacements.parents[s.result-s.count];}s.replacements=Replacements::new();s.phase=if s.progress==armor::ARMOR.len()+data::DECO.len(){Phase::Searching}else{Phase::Preparing};s.search=skills::SearchBudget::new();s.status="Improving the best builds found so far...";},_=>start()}}
pub fn dismiss_details(){let s=mutable();s.effect=None;s.skills=false;s.jewels=false;}
pub fn browse(){let s=mutable();if s.count>0{s.view_pinned=true;}}
pub fn pause(){let s=mutable();if matches!(s.phase,Phase::Preparing|Phase::Searching){s.phase=Phase::Paused;s.status="Search paused. Y resumes.";}}

fn put(g:&mut solver::Gear,tree:u8,value:i8,s:&State){for i in 0..s.goal_count{if data::ACTIVATIONS[s.goals[i]].tree==tree{g.points[i]+=i16::from(value);g.present|=1<<i;}}
 if let Some(id)=s.focus{if data::ACTIVATIONS[id].tree==tree{g.points[s.goal_count]+=i16::from(value);g.present|=1<<s.goal_count;}}
 if let Some(id)=s.focus_extra{if data::ACTIVATIONS[id].tree==tree{let i=s.goal_count+usize::from(s.focus.is_some());g.points[i]+=i16::from(value);g.present|=1<<i;}}
 if let Some(id)=s.focus_third{if data::ACTIVATIONS[id].tree==tree{let i=s.goal_count+usize::from(s.focus.is_some())+usize::from(s.focus_extra.is_some());g.points[i]+=i16::from(value);g.present|=1<<i;}}
 if let Some(id)=s.focus_fourth{if data::ACTIVATIONS[id].tree==tree{let i=s.goal_count+usize::from(s.focus.is_some())+usize::from(s.focus_extra.is_some())+usize::from(s.focus_third.is_some());g.points[i]+=i16::from(value);g.present|=1<<i;}}
 if tree==data::SKILL_PLUS{g.extra[0]+=i16::from(value);}if tree==data::TALISMAN_BOOST{g.extra[1]+=i16::from(value);}if tree==data::TORSO_UP{g.torso_up=true;}
}
struct Catalog<'a>(&'a State,bool);
impl Catalog<'_>{
 fn index(&self,k:usize,i:u32)->u32{if self.1{self.0.focus_mask.index(k,i)}else{i}}
 fn charm_index(&self,index:u32)->Option<usize>{let index=self.index(5,index);if index==0{None}else{Some(if self.0.focus_task<=self.0.focus_count+1{self.0.charm_ids[index as usize-1]as usize}else{index as usize-1})}}
}
impl solver::Catalog for Catalog<'_>{
 fn preserves_armor_extras(&self,slot:usize,better:u32,worse:u32)->bool{
  let s=self.0;
  #[cfg(target_arch="arm")]if s.joint&&s.joint_seed.started&&!s.joint_seed.done{return true;}
  if s.goal_count!=0||s.offense.is_none(){return true;}let b=&armor::ARMOR[(s.armor_ids[slot][self.index(slot,better)as usize]&0x7fff)as usize];let a=&armor::ARMOR[(s.armor_ids[slot][self.index(slot,worse)as usize]&0x7fff)as usize];
  let ar=&armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize];let br=&armor::SKILLS[b.skill as usize..b.skill as usize+b.skill_count as usize];
  // Project unrelated benefits only in seed searches. Their own targets and
  // the full fallback retain those alternatives; no new penalty may be hidden.
  for &(native,_)in ar.iter().chain(br){let tree=data::ARMOR_TREES[native as usize];let signed_affinity=s.offense.is_some_and(|w|w.affinity<0)&&matches!(tree,70|71);if !signed_affinity&&s.focus.into_iter().chain(s.focus_extra).chain(s.focus_third).chain(s.focus_fourth).any(|id|data::ACTIVATIONS[id].tree==tree){continue;}let value=|rows:&[(u8,i8)]|rows.iter().filter(|&&(t,_)|t==native).map(|&(_,v)|i16::from(v)).sum::<i16>();let(a,b)=(value(ar),value(br));if signed_affinity&&a!=b||b.min(0)<a.min(0){return false;}}
  true
 }
 fn verified(&self,kind:usize,index:u32)->bool{match kind{0..=4=>self.0.armor_ids[kind][self.index(kind,index)as usize]&0x8000==0,6=>self.0.jewel_ids[self.index(6,index)as usize]&0x8000==0,_=>true}}

 fn armor_count(&self,slot:usize)->u32{if self.1{self.0.focus_mask.count(slot)}else{u32::from(self.0.armor_count[slot])}}
 fn armor(&self,slot:usize,index:u32)->solver::Gear{let a=&armor::ARMOR[(self.0.armor_ids[slot][self.index(slot,index)as usize]&0x7fff)as usize];let mut g=solver::Gear::default();g.slots=a.slots;for &(tree,value)in &armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize]{put(&mut g,data::ARMOR_TREES[tree as usize],value,self.0);}g}
 fn preserves_charm_extras(&self,better:u32,worse:u32)->bool{
  // Extra positive skills are explored by their own seeds and broad passes.
  // Never trade a clean charm for an unprojected negative skill in a seed.
  let p=player::snapshot();let b=self.charm_index(better);let a=self.charm_index(worse);
  let points=|id:Option<usize>,tree:u8|id.map_or(0,|i|p.charms[i].skills.iter().filter(|v|v.tree==tree).map(|v|i16::from(v.points)).sum::<i16>());
  for id in [a,b].into_iter().flatten(){for v in p.charms[id].skills{if v.tree!=0{let x=points(b,v.tree);let y=points(a,v.tree);if x.min(0)<y.min(0){return false;}}}}true
 }
 fn charm_count(&self)->u32{if self.1{self.0.focus_mask.count(5)}else if self.0.focus_task<=self.0.focus_count+1{self.0.charm_count as u32+1}else{player::snapshot().charm_count as u32+1}}
 fn charm(&self,index:u32)->solver::Gear{let mut g=solver::Gear::default();if let Some(id)=self.charm_index(index){let a=&player::snapshot().charms[id];g.slots=a.slots;for skill in a.skills{if skill.tree!=0{put(&mut g,skill.tree,skill.points,self.0);}}}g}
 fn jewel_count(&self)->u32{if self.1{self.0.focus_mask.count(6)}else{self.0.jewel_count as u32}}
 fn jewel(&self,index:u32)->solver::Jewel{let a=&data::DECO[(self.0.jewel_ids[self.index(6,index)as usize]&0x7fff)as usize];let mut g=solver::Gear::default();for &(tree,value)in &data::POINTS[a.skill as usize..a.skill as usize+a.skill_count as usize]{put(&mut g,tree,value,self.0);}solver::Jewel{points:g.points,present:g.present,slots:a.slots,extra:g.extra}}
}
fn defense_priority(p:[u32;6],defense:u32)->[u32;7]{[p[0],p[1],p[2],p[3],p[4],p[5],65535-defense]}
fn owned_seed_pool(automatic:bool,owned_only:bool,all:[u16;5],owned:[u16;5],selected:&mut[u16;5])->bool{
 let warm=automatic&&!owned_only&&!owned.contains(&0)&&all!=owned;*selected=if warm{owned}else{all};warm
}
fn prepare_owned_seed(s:&mut State){
 let mut counts=[0;5];let mut verified=[0;5];let owned=&s.owned[..s.owned_count];
 for slot in 0..5{let ids=&mut s.armor_ids[slot][..s.armor_count[slot]as usize];
  let is_owned=|id:u16|{let a=&armor::ARMOR[(id&0x7fff)as usize];owned.binary_search(&((u32::from(a.slot)<<16)|u32::from(a.native))).is_ok()};
  ids.sort_unstable_by_key(|&id|(id&0x8000!=0,!is_owned(id),core::cmp::Reverse(armor::ARMOR[(id&0x7fff)as usize].defense),id));counts[slot]=ids.iter().take_while(|&&id|is_owned(id)).count()as u16;verified[slot]=ids.iter().take_while(|&&id|id&0x8000==0).count()as u16;
 }
 s.available_count=s.armor_count;s.available_jewel_count=s.jewel_count;
 let known_jewels=s.jewel_ids[..s.jewel_count].iter().take_while(|&&id|id&0x8000==0).count();
 s.verified_seed=!s.joint&&s.goal_count==0&&s.offense.is_some()&&!s.owned_only&&!verified.contains(&0)&&(verified!=s.available_count||known_jewels<s.jewel_count);
 if s.verified_seed{
  s.owned_seed=!counts.contains(&0)&&counts!=verified;
  s.armor_count=if s.owned_seed{counts}else{verified};s.jewel_count=known_jewels;return;
 }
 s.owned_seed=owned_seed_pool(!s.joint&&s.goal_count==0&&s.offense.is_some(),s.owned_only,s.available_count,counts,&mut s.armor_count);
}
fn expand_owned_seed(s:&mut State){
 if s.owned_seed&&s.verified_seed{
  s.owned_seed=false;
  for k in 0..5{s.armor_count[k]=s.armor_ids[k][..s.available_count[k]as usize].partition_point(|id|id&0x8000==0)as u16;}
  s.bonus=None;s.solver=None;prepare_focus(s);start_focus(s,0);s.status="Searching confirmed recipes...";return;
 }
 s.owned_seed=false;s.verified_seed=false;s.armor_count=s.available_count;s.jewel_count=s.available_jewel_count;s.bonus=None;s.solver=None;prepare_focus(s);start_focus(s,0);s.status="Searching all available armor; keeping the best owned builds...";}
// A complete incumbent exists before expensive target planning. It is an
// initial suggestion, never a proof that the best build has been found.
fn initial_suggestion(s:&mut State){
 if s.goal_count!=0||s.offense.is_none(){return;}
 let mut r=solver::Solution{armor:[0;5],charm:0,jewels:[solver::Placement::default();solver::MAX_JEWELS],jewel_count:0,totals:[0;6]};
 let Some(score)=bonus_score(s,&mut r)else{return;};retain(s,r,rank(s,&r));
 // The confirmed pass is already a warm start for the full catalog. Spend
 // its time solving skill combinations instead of another greedy opening.
 if s.verified_seed{s.bootstrapping=false;s.status="Searching confirmed equipment and decorations...";return;}
 let(capacity,_)=slots_for(s,&r);
 let _=capacity;s.opening=Some(Opening{candidate:r,score:opening_score(score),group:0,index:0,pass:0,changed:false});s.bootstrapping=true;s.status="Improving the initial armor and charm suggestion...";
}
// A bounded coordinate pass finds useful armor/charm combinations before
// enumerating theoretical multi-skill targets. Partial offensive points guide
// this pass; final results use recommendations, honest damage, then defense.
fn opening_score(p:[u32;13])->[u32;13]{[p[0],p[1],p[2],p[6],p[3],p[4],p[5],p[7],p[8],p[9],p[10],p[11],p[12]]}
// A weaker undecorated skill profile can overtake the current leader after
// jewel placement. Freeze a few distinct candidates before result sorting can
// replace or reorder them; refine each one rather than only the greedy winner.
fn opening_variants(results:&[Option<solver::Solution>],count:usize)->[Option<solver::Solution>;4]{
 let mut out=[None;4];let mut n=0;for &r in &results[..count]{let Some(r)=r else{continue;};if out[..n].iter().any(|old:&Option<solver::Solution>|old.is_some_and(|old|old.armor==r.armor&&old.charm==r.charm)){continue;}out[n]=Some(r);n+=1;if n==out.len(){break;}}out
}
fn next_opening_variant(s:&mut State)->bool{
 while s.opening_variant<s.opening_variants.len(){let next=s.opening_variants[s.opening_variant].take();s.opening_variant+=1;let Some(mut r)=next else{continue;};let Some(score)=bonus_score(s,&mut r)else{continue;};let(capacity,_)=slots_for(s,&r);s.bonus=solver::DecorationRefiner::new(r,capacity,|j|data::DECO[(s.jewel_ids[j as usize]&0x7fff)as usize].slots,score);if s.bonus.is_some(){s.status="Trying jewels on alternate opening builds...";return true;}}
 false
}
fn opening_slice(s:&mut State){
 let Some(mut work)=s.opening.take()else{return;};
 for _ in 0..8{
  let count=if work.group<5{usize::from(s.armor_count[work.group])}else{s.charm_count+1};
  if work.index==count{
   work.group+=1;work.index=0;if work.group==6{if work.changed&&work.pass<2{work.group=0;work.pass+=1;work.changed=false;}else{
    publish_improvement(s,work.candidate);s.opening_variants=opening_variants(&s.results,s.count);s.opening_variant=0;next_opening_variant(s);return;
   }}continue;
  }
  let mut r=work.candidate;if work.group<5{r.armor[work.group]=work.index as u32;}else{r.charm=if work.index==0{0}else{u32::from(s.charm_ids[work.index-1])+1};}work.index+=1;s.visited+=1;
  if let Some(score)=bonus_score(s,&mut r){let score=opening_score(score);if score<work.score{work.candidate=r;work.score=score;work.changed=true;}}
 }
 publish_improvement(s,work.candidate);s.opening=Some(work);
}
fn publish_improvement(s:&mut State,mut r:solver::Solution){if s.joint&&bonus_score(s,&mut r).is_none(){return;}trim_jewels(s,&mut r);if s.joint&&s.goal_count>0&&bonus_score(s,&mut r).is_none(){return;}let score=rank(s,&r);retain(s,r,score);}
pub fn stage()->&'static str{let s=state();if s.joint&&s.phase==Phase::Searching{return "Comparing weapons, armor and charms";}if s.phase==Phase::Preparing{"Checking equipment availability"}else if s.opening.is_some(){"Choosing initial armor and charm"}else if s.bootstrapping{"Improving jewels for the initial build"}else if s.focus_scan<data::ACTIVATIONS.len(){"Checking useful skill targets"}else if s.seed_stage<4{"Planning damage combinations"}else if s.bonus.is_some(){"Improving jewel placements"}else{"Searching armor and charms"}}
// Seed targets are discovered from the captured catalog, never hardcoded.
fn prepare_focus(s:&mut State){s.seed_stage=0;s.seed_i=0;s.seed_j=1;s.seed_k=2;s.seed_count=0;s.focus_third=None;s.focus_fourth=None;s.focus_extra=None;s.focus=None;s.focus_count=0;s.focus_scan=0;}
// Inspect one bonus tree per slice while planning seeds.
fn scan_focus(s:&mut State){
 if s.goal_count==solver::MAX_GOALS{s.focus_scan=data::ACTIVATIONS.len();return;}
 while s.focus_scan<data::ACTIVATIONS.len(){let id=s.focus_scan;s.focus_scan+=1;let a=&data::ACTIVATIONS[id];
  if a.points<=0||!applicable(a.tree)||s.goals[..s.goal_count].iter().any(|&g|data::ACTIVATIONS[g].tree==a.tree){continue;}
  let damage=damage_preference(s,id);if s.goal_count==0&&s.offense.is_some()&&damage==0{continue;}
  if damage==0&&data::ACTIVATIONS.iter().any(|b|b.tree==a.tree&&b.points>0&&b.points<a.points){continue;}s.focus=Some(id);
  let c=Catalog(s,false);let mut potential=0i32;let mut overlap=0i32;let mut chest=0;let mut copies=0;
  for k in 0..5{let mut max=0;let mut shared=0;let mut copy=false;for i in 0..c.armor_count(k){let g=c.armor(k,i);copy|=g.torso_up;let p=i32::from(g.points[s.goal_count]).max(0);max=max.max(p);if g.points[..s.goal_count].iter().any(|&v|v>0){shared=shared.max(p);}}if k==1{chest=max;}else if copy{copies+=1;}potential+=max;overlap+=shared;}
  potential+=copies*chest;
  let charm=(0..c.charm_count()).map(|i|i32::from(c.charm(i).points[s.goal_count]).max(0)).max().unwrap_or(0);potential+=charm;overlap+=charm;
  potential+=(0..c.jewel_count()).map(|i|{let j=c.jewel(i);i32::from(j.points[s.goal_count]).max(0)*3/i32::from(j.slots.max(1))}).max().unwrap_or(0)*(7+copies);
  if potential>=i32::from(a.points){s.focus_targets[s.focus_count]=(id as u16,u16::MAX,u16::MAX,u16::MAX,(overlap*100/i32::from(a.points)).clamp(0,65535)as u16,(potential*100/i32::from(a.points)).clamp(0,65535)as u16);s.focus_count+=1;}
  s.focus=None;if s.focus_scan==data::ACTIVATIONS.len(){break;}return;
 }
 if let Some(w)=s.offense.filter(|_|s.goal_count==0){
  s.seed_singles=s.focus_count;s.seed_count=0;s.seed_stage=1;s.seed_i=0;s.seed_j=1;s.seed_k=2;
  for n in 0..s.focus_count{let id=s.focus_targets[n].0 as usize;let a=&data::ACTIVATIONS[id];let relevant=damage_relevant(w,a.tree)||damage_preference(s,id)>0;let gain=target_gain(s,s.focus_targets[n]);store_gain(&mut s.focus_targets[n],gain);if relevant&&s.seed_count<s.seed_ids.len(){s.seed_ids[s.seed_count]=n as u16;s.seed_count+=1;}}
 }else{finish_seeds(s);}
}
fn stored_gain(t:(u16,u16,u16,u16,u16,u16))->u32{u32::from(t.4)|(u32::from(t.5)<<16)}
fn store_gain(t:&mut(u16,u16,u16,u16,u16,u16),gain:u32){t.4=gain as u16;t.5=(gain>>16)as u16;}
fn keep_damage_seed(s:&mut State,mut target:(u16,u16,u16,u16,u16,u16),gain:u32,limit:usize){
 let mut ids=[target.0,target.1,target.2,target.3];ids.sort_unstable();target.0=ids[0];target.1=ids[1];target.2=ids[2];target.3=ids[3];
 if s.focus_targets[..s.focus_count].iter().any(|t|[t.0,t.1,t.2,t.3]==ids){return;}
 store_gain(&mut target,gain);if s.focus_count<s.seed_singles+limit{s.focus_targets[s.focus_count]=target;s.focus_count+=1;}else if let Some((at,&worst))=s.focus_targets[s.seed_singles..s.focus_count].iter().enumerate().min_by_key(|(_,t)|stored_gain(**t)){if gain>stored_gain(worst){s.focus_targets[s.seed_singles+at]=target;}}}
// Advance bounded pair, triple and four-skill proposals between deadline checks.
fn seed_slice(s:&mut State){if s.offense.is_none(){s.seed_stage=4;return;}let n=s.seed_count;
 for _ in 0..8{
  if s.seed_stage==1{
   // The short owned-gear pass tries pairs promptly; the full pass also plans triples.
   if s.seed_i>=n.saturating_sub(1){s.seed_stage=2;s.seed_i=0;s.seed_j=1;s.seed_k=2;continue;}
   if s.seed_j>=n{s.seed_i+=1;s.seed_j=s.seed_i+1;continue;}
   let x=s.seed_ids[s.seed_i]as usize;let y=s.seed_ids[s.seed_j]as usize;s.seed_j+=1;let a=s.focus_targets[x].0;let b=s.focus_targets[y].0;if data::ACTIVATIONS[a as usize].tree==data::ACTIVATIONS[b as usize].tree{continue;}let target=(a,b,u16::MAX,u16::MAX,0,0);let gain=target_gain(s,target);if gain>stored_gain(s.focus_targets[x]).max(stored_gain(s.focus_targets[y])){keep_damage_seed(s,target,gain,32);}
  }else if s.seed_stage==2{
   if s.seed_i>=n.saturating_sub(2){if s.owned_seed{finish_seeds(s);return;}s.seed_stage=3;s.seed_i=s.seed_singles;s.seed_j=0;continue;}
   if s.seed_j>=n.saturating_sub(1){s.seed_i+=1;s.seed_j=s.seed_i+1;s.seed_k=s.seed_j+1;continue;}
   if s.seed_k>=n{s.seed_j+=1;s.seed_k=s.seed_j+1;continue;}
   let a=s.focus_targets[s.seed_ids[s.seed_i]as usize].0;let b=s.focus_targets[s.seed_ids[s.seed_j]as usize].0;let c=s.focus_targets[s.seed_ids[s.seed_k]as usize].0;s.seed_k+=1;let ta=data::ACTIVATIONS[a as usize].tree;let tb=data::ACTIVATIONS[b as usize].tree;let tc=data::ACTIVATIONS[c as usize].tree;if ta==tb||ta==tc||tb==tc{continue;}let target=(a,b,c,u16::MAX,0,0);let gain=target_gain(s,target);let pair=target_gain(s,(a,b,u16::MAX,u16::MAX,0,0)).max(target_gain(s,(a,c,u16::MAX,u16::MAX,0,0))).max(target_gain(s,(b,c,u16::MAX,u16::MAX,0,0)));if gain>pair{keep_damage_seed(s,target,gain,48);}
  }else if s.seed_stage==3{
   if s.seed_i>=s.focus_count{finish_seeds(s);return;}
   let triple=s.focus_targets[s.seed_i];
   if triple.2==u16::MAX||triple.3!=u16::MAX||s.seed_j>=n{s.seed_i+=1;s.seed_j=0;continue;}
   let id=s.focus_targets[s.seed_ids[s.seed_j]as usize].0;s.seed_j+=1;
   if [triple.0,triple.1,triple.2].iter().any(|&v|data::ACTIVATIONS[v as usize].tree==data::ACTIVATIONS[id as usize].tree){continue;}
   // Try one minimum-tier query per four-tree family. Higher natural tiers
   // remain eligible; impossible max-tier variants must not crowd these out.
   let minimum=|id:u16|{let tree=data::ACTIVATIONS[id as usize].tree;data::ACTIVATIONS.iter().enumerate().filter(|(_,a)|a.tree==tree&&a.points>0).min_by_key(|(_,a)|a.points).map_or(id,|(i,_)|i as u16)};
   let target=(minimum(triple.0),minimum(triple.1),minimum(triple.2),minimum(id),0,0);let gain=target_gain(s,target);
   if gain>0{keep_damage_seed(s,target,gain,80);}
  }else{return;}
 }
}
fn finish_seeds(s:&mut State){let automatic=s.offense.is_some()&&s.goal_count==0;let profile=s.priority;
 s.focus_targets[..s.focus_count].sort_unstable_by_key(|&(id,extra,third,fourth,overlap,potential)|(core::cmp::Reverse(if automatic{stored_gain((id,extra,third,fourth,overlap,potential))}else{0}),core::cmp::Reverse(profile.map_or(0,|p|{let(c,w)=p.activation_preference(data::ACTIVATIONS[id as usize].tree,i16::from(data::ACTIVATIONS[id as usize].points));if c==0{0}else{(4-p.order.iter().position(|&v|v==4-c).unwrap_or(3)as u32)*1000+w}})),core::cmp::Reverse(if automatic{0}else{overlap}),core::cmp::Reverse(if automatic{0}else{potential}),id,extra,third,fourth));
 s.damage_focuses=if automatic{s.focus_targets[..s.focus_count].iter().take_while(|&&t|stored_gain(t)>0).count()}else{0};s.seed_stage=4;if automatic&&s.focus_count>0{start_focus(s,1);}
}

// Ordinal search guidance is separate from the displayed damage index.
fn recommendation_gain(s:&State,w:crate::set_offense::Weapon,p:&[i16;206])->u32{
 let baseline=crate::set_offense::metrics(w,&[0;206]).map_or(0,|m|m.score);
 let damage=crate::set_offense::metrics(w,p).map_or(0,|m|m.score.saturating_sub(baseline));
 let primary=s.priority.map_or(0,|profile|profile.primary_score(&skills::Totals{points:*p,present:[false;206]},data::ACTIVATIONS.iter().filter(|a|applicable(a.tree)).map(|a|(a.tree,a.points))));
 primary.saturating_mul(1_000_000).saturating_add(damage.min(999_999))
}
fn target_gain(s:&State,t:(u16,u16,u16,u16,u16,u16))->u32{let Some(w)=s.offense else{return 0;};let mut p=[0;206];for id in [t.0,t.1,t.2,t.3]{if id==u16::MAX{continue;}let a=&data::ACTIVATIONS[id as usize];p[a.tree as usize]=i16::from(a.points);}recommendation_gain(s,w,&p)}
pub fn weapon_slots()->u8{state().weapon_slots}
fn focus_query(s:&State)->solver::Query{let mut q=solver::Query::default();q.goal_count=(s.goal_count+usize::from(s.focus.is_some())+usize::from(s.focus_extra.is_some())+usize::from(s.focus_third.is_some())+usize::from(s.focus_fourth.is_some()))as u8;q.weapon_slots=s.weapon_slots;q.native_wrapping=true;
 for i in 0..q.goal_count as usize{let id=if i<s.goal_count{s.goals[i]}else if i==s.goal_count{s.focus.unwrap()}else if i==s.goal_count+1{s.focus_extra.unwrap()}else if i==s.goal_count+2{s.focus_third.unwrap()}else{s.focus_fourth.unwrap()};let a=&data::ACTIVATIONS[id];q.goals[i]=solver::Goal{threshold:i16::from(a.points),at_least:a.points>0};if(144..=179).contains(&a.tree){q.boost_nonzero|=1<<i;}}q
}
// Tasks: original seed, single/paired bonus seeds, frontier broad pass, exhaustive broad pass.
fn start_focus(s:&mut State,task:usize){s.focus_task=task;s.focus=if task>0&&task<=s.focus_count{Some(s.focus_targets[task-1].0 as usize)}else{None};s.focus_extra=if task>0&&task<=s.focus_count&&s.focus_targets[task-1].1!=u16::MAX{Some(s.focus_targets[task-1].1 as usize)}else{None};s.focus_third=if task>0&&task<=s.focus_count&&s.focus_targets[task-1].2!=u16::MAX{Some(s.focus_targets[task-1].2 as usize)}else{None};s.focus_fourth=if task>0&&task<=s.focus_count&&s.focus_targets[task-1].3!=u16::MAX{Some(s.focus_targets[task-1].3 as usize)}else{None};s.focus_mask=crate::set_focus::Mask::new();s.focus_found=0;s.solver=None;}
fn advance_focus(s:&mut State){if s.focus_task<s.focus_count+2{start_focus(s,s.focus_task+1);}else if s.owned_seed||s.verified_seed{expand_owned_seed(s);}else{s.phase=Phase::Complete;s.status=if s.count==0{"Search complete: no matching build."}else if s.goal_count==0&&s.offense.is_some(){"Search complete. Ranked by equipped-weapon damage."}else{"Search complete. Ranked by activated skills."};}}

pub fn tick(){
 // ImGui caps DeltaTime at 100 ms. Use monotonic time even on slow frames.
 #[cfg(not(test))]let now=scheduling_ticks() as f64 / 19_200_000.0;
 #[cfg(test)]let now=0.0;
 tick_at(now);
}
// The deadline is cooperative: one existing slice may overrun the 1 ms window.
// The slice ceiling also bounds work if the clock stops advancing.
pub(crate) fn run_slices<T>(work:&mut T,mut clock:impl FnMut()->u64,active:impl Fn(&T)->bool,mut slice:impl FnMut(&mut T)->bool){
 if !active(work){return;}
 let start=clock();let mut previous=start;
 for _ in 0..8{
  if !slice(work)||!active(work){return;}
  let now=clock();
  if now<previous||now-start>=19_200{return;}
  previous=now;
 }
}
fn scheduling_ticks()->u64{
 #[cfg(target_arch="arm")]unsafe{
  // GetSystemTick is supplied by the recomp kernel at the Switch's 19.2 MHz.
  let lo:u32;let hi:u32;
  core::arch::asm!("svc #0x1e",out("r0")lo,out("r1")hi,options(nostack));
  (u64::from(hi)<<32)|u64::from(lo)
 }
 #[cfg(all(not(target_arch="arm"),not(test)))]{(crate::preview_time()*19_200_000.0)as u64}
 #[cfg(all(not(target_arch="arm"),test))]{0}
}
fn search_active(s:&State)->bool{s.show_results&&matches!(s.phase,Phase::Preparing|Phase::Searching)}
fn progress(s:&State)->(Phase,usize,u64,usize,usize,bool,u8,bool,bool,usize,(u8,usize,usize,usize)){
 (s.phase,s.progress,s.visited,s.focus_scan,s.focus_task,s.focus_mask.ready,s.focus_found,s.solver.is_some(),s.bonus.is_some(),s.count,(s.seed_stage,s.seed_i,s.seed_j,s.seed_k))
}
pub fn tick_at(now:f64){
 tick_with_clock(now,scheduling_ticks);
 let s=mutable();
 if !s.show_results||!matches!(s.phase,Phase::Paused|Phase::Complete)||s.available_count[0]==0{return;}
 run_slices(s,scheduling_ticks,|s|s.replacements.task<s.count*5&&s.replacements.count<LIMIT,replacement_slice);
 #[cfg(target_arch="arm")]if s.joint{show_result_weapon(s);}
}
pub(crate) fn tick_with_clock(now:f64,clock:impl FnMut()->u64){
 let s=mutable();if !s.show_results{return;}
 #[cfg(target_arch="arm")]if s.joint{if let Some(node)=s.search_weapon{apply_weapon(s,node);}if search_active(s)&&stop_search(s,now){return;}}
 if !crate::set_unlock::ready(){s.solver=None;s.count=0;s.replacements=Replacements::new();s.results.fill(None);s.phase=Phase::Unavailable;s.status="Character or scene changed. Return to skill selection and search again.";return;}
 run_slices(s,clock,search_active,|s|{
  #[cfg(target_arch="arm")]if s.joint&&s.phase==Phase::Searching{joint_slice(s);return true;}
  let before=progress(s);tick_slice(s,now);progress(s)!=before
 });
 #[cfg(target_arch="arm")]if s.joint{show_result_weapon(s);}
}
fn tick_slice(s:&mut State,now:f64){
 if s.phase==Phase::Preparing{if !crate::set_unlock::tick(){return;}
  #[cfg(target_arch="arm")]if s.joint&&!s.joint_ready{prepare_joint(s);return;}
  let end=(s.progress+32).min(armor::ARMOR.len()+data::DECO.len());let p=player::snapshot();
  while s.progress<end{let i=s.progress;s.progress+=1;
   if i<armor::ARMOR.len(){let a=&armor::ARMOR[i];if s.owned_only&&!owns_in(s,i){continue;}if a.native==65535||a.hunter!=2&&Some(a.hunter)!=p.hunter||a.gender!=2&&Some(a.gender)!=p.gender{continue;}
    let available=if owns_in(s,i){Some(true)}else{crate::set_unlock::armor(a)};
    match available{Some(true)|None=>{let n=s.armor_count[a.slot as usize]as usize;if n>=1200{s.phase=Phase::Unavailable;s.status="Armor candidate capacity exceeded; search was not truncated.";return;}s.armor_ids[a.slot as usize][n]=i as u16|if available.is_none(){0x8000}else{0};s.armor_count[a.slot as usize]+=1;},Some(false)=>{}}
   }else{let id=i-armor::ARMOR.len();let available=crate::set_unlock::decoration(data::DECO[id].native);match available{Some(true)|None=>{if s.jewel_count==256{s.phase=Phase::Unavailable;s.status="Decoration capacity exceeded.";return;}s.jewel_ids[s.jewel_count]=id as u16|if available.is_none(){0x8000}else{0};s.jewel_count+=1;},Some(false)=>{}}}
  }
  if s.progress==armor::ARMOR.len()+data::DECO.len(){if s.armor_count.contains(&0){s.phase=Phase::Complete;s.status="No available armor for at least one equipment slot.";return;}
   if let Some(w)=s.offense{
    // Visit useful damage/required jewels early in every bounded refinement;
    // preserve all remaining jewels and stable IDs for the rest of the search.
    let goals=s.goals;let n=s.goal_count;
    s.jewel_ids[..s.jewel_count].sort_unstable_by_key(|&id|{let d=&data::DECO[(id&0x7fff)as usize];let rows=&data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize];let required=rows.iter().any(|&(t,v)|v>0&&goals[..n].iter().any(|&g|data::ACTIVATIONS[g].tree==t));let damage=rows.iter().any(|&(t,v)|v>0&&damage_relevant(w,t));(id&0x8000!=0,if required{0}else if damage{1}else{2},d.slots,id)});
   }
   prepare_owned_seed(s);prepare_focus(s);start_focus(s,0);s.phase=Phase::Searching;s.status="Searching focused skill combinations...";
   if !s.joint{initial_suggestion(s);}
  }return;
 }
 if s.phase!=Phase::Searching{return;}
 if stop_search(s,now){return;}
 if s.verified_seed&&s.search.elapsed>=45.0{expand_owned_seed(s);return;}
 if s.bootstrapping{
  if s.opening.is_some(){opening_slice(s);return;}
  if let Some(mut bonus)=s.bonus.take(){let before=bonus.work_done;let(found,done)=bonus.tick(s.jewel_count as u32,|j|data::DECO[(s.jewel_ids[j as usize]&0x7fff)as usize].slots,|r|bonus_score(s,r),32);s.visited+=bonus.work_done-before;publish_improvement(s,found);if done{if !next_opening_variant(s){s.bootstrapping=false;s.owned_started=s.search.elapsed;s.status="Searching focused damage combinations...";}}else{s.bonus=Some(bonus);}}else{s.bootstrapping=false;s.owned_started=s.search.elapsed;}return;
 }
 if s.owned_seed&&s.search.elapsed>=s.owned_started+8.0{expand_owned_seed(s);return;}
 if s.focus_scan<data::ACTIVATIONS.len(){scan_focus(s);return;}
 if s.goal_count==0&&s.offense.is_some()&&s.seed_stage<4{seed_slice(s);return;}
 if s.focus_task<=s.focus_count+1&&!s.focus_mask.ready{
  let mut mask=core::mem::replace(&mut s.focus_mask,crate::set_focus::Mask::new());let work=mask.tick(&Catalog(s,false),s.goal_count+usize::from(s.focus.is_some())+usize::from(s.focus_extra.is_some())+usize::from(s.focus_third.is_some())+usize::from(s.focus_fourth.is_some()),s.focus_task<=s.focus_count&&!negative_goals(s),2048);s.focus_mask=mask;s.visited+=u64::from(work);return;
 }
 if s.bonus.is_none(){
  // Seed budgets only affect prioritization. The final pass retains every candidate.
  // Solve the requested core before spending the deadline on harder bonus goals.
  let seed=s.focus_task<=s.focus_count;let limit=if seed&&s.focus_task==0&&s.count==0{u64::MAX}else if seed{131_072}else if s.focus_task==s.focus_count+1{20_000_000}else{u64::MAX};
  if (seed&&s.focus_found>=1||s.focus_task==s.focus_count+1&&s.focus_found>=30)||s.solver.as_ref().is_some_and(|e|e.work_done>=limit){advance_focus(s);return;}
  if s.solver.is_none(){s.solver=Some(solver::Solver::new(focus_query(s)));}
 }
 if let Some(mut bonus)=s.bonus.take(){
  let before=bonus.work_done;
  let (found,done)=bonus.tick(s.jewel_count as u32,|j|data::DECO[(s.jewel_ids[j as usize]&0x7fff)as usize].slots,|candidate|bonus_score(s,candidate).filter(|score|score[1]<=s.bonus_penalties),32);
  s.visited+=bonus.work_done-before;
  if !done&&s.goal_count==0&&s.offense.is_some(){publish_improvement(s,found);}
  if done{let mut found=found;trim_jewels(s,&mut found);let score=rank(s,&found);retain(s,found,score);s.focus_found=s.focus_found.saturating_add(1);s.status="Searching other armor and charm combinations...";}
  else{s.bonus=Some(bonus);}
  stop_search(s,now);return;
 }
 let Some(mut engine)=s.solver.take()else{return;};let before=engine.work_done;let result=engine.tick(&Catalog(s,s.focus_task<=s.focus_count+1),256);s.visited+=engine.work_done-before;s.solver=Some(engine);
 match result{solver::Tick::Working=>{},solver::Tick::Found(found)=>{
  let mut found=found;
  if s.focus_task<=s.focus_count+1{found.charm=s.focus_mask.index(5,found.charm);if found.charm>0{found.charm=u32::from(s.charm_ids[found.charm as usize-1])+1;}for k in 0..5{found.armor[k]=s.focus_mask.index(k,found.armor[k]);}for p in &mut found.jewels[..found.jewel_count as usize]{p.jewel=s.focus_mask.index(6,p.jewel);}}
  if let Some(score)=bonus_score(s,&mut found){
   s.status="Refining decorations for this build...";s.bonus_penalties=score[1];
   let (capacity,_)=slots_for(s,&found);
   s.bonus=solver::DecorationRefiner::new(found,capacity,|j|data::DECO[(s.jewel_ids[j as usize]&0x7fff)as usize].slots,score);
   if let Some(engine)=s.solver.as_mut(){engine.next_equipment();}
   stop_search(s,now);return;
  }

 },solver::Tick::Complete=>{advance_focus(s);},solver::Tick::Cancelled=>{s.phase=Phase::Paused;s.status="Search paused.";},solver::Tick::InvalidCatalog=>{s.phase=Phase::Unavailable;s.status="The equipment snapshot or search data is invalid.";}}
 if s.phase==Phase::Searching{stop_search(s,now);}

}
fn pages(s:&State)->usize{s.count+s.replacements.count}
pub fn page_count()->usize{pages(state())}
pub fn displayed(s:&State)->Option<&solver::Solution>{
 s.results.get(s.result).filter(|_|s.result<pages(s))?.as_ref()
}
fn fit_swap(s:&State,mut r:solver::Solution,original:&skills::Totals)->Option<solver::Solution>{
 // Match positive and negative tiers, including effects copied from the chest.
 let mismatch=|next:&skills::Totals|data::ACTIVATIONS.iter().find(|a|{
  let reached=|p:i16|if a.points<0{p<=a.points as i16}else{p>=a.points as i16};
  let t=a.tree as usize;reached(original.points[t])!=reached(next.points[t])
 });
 let next=evaluate(s,&r);
 let Some(first)=mismatch(&next)else{return Some(r);};
 let at=r.jewel_count as usize;if at>=r.jewels.len(){return None;}
 let (capacity,used)=slots_for(s,&r);
 let tree=first.tree as usize;let increase=next.points[tree]<original.points[tree];
 r.jewel_count+=1;
 for (j,&code) in s.jewel_ids[..s.available_jewel_count].iter().enumerate(){
  if code&0x8000!=0{continue;}
  let d=&data::DECO[code as usize];
  if !data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize].iter().any(|&(t,v)|t==first.tree&&(v>0)==increase){continue;}
  for k in 0..7{
   if capacity[k]<used[k]+d.slots{continue;}
   r.jewels[at]=solver::Placement{gear:k as u8,jewel:j as u32};
   if mismatch(&evaluate(s,&r)).is_none(){return Some(r);}
  }
 }
 None
}
// One confirmed replacement per slot and parent. Prefer owned pieces,
// then higher defense. Keep the same weapon, charm and active skill tiers.
fn replacement_slice(s:&mut State)->bool{
 let task=s.replacements.task;let parent=task/5;let slot=task%5;
 let Some(base)=s.results[parent]else{return false;};
 let node=s.result_weapons[parent];
 #[cfg(target_arch="arm")]if s.joint&&node!=NO_WEAPON{apply_weapon(s,node as usize);}
 let used=slots_for(s,&base).1[slot];let original=evaluate(s,&base);
 let priority=|r:&solver::Solution|{let i=id(s,r,slot);(owns_in(s,i),armor::ARMOR[i].defense,core::cmp::Reverse(r.jewel_count))};
 let n=s.available_count[slot]as usize;let end=(s.replacements.index+8).min(n);
 let mut best=s.replacements.best;
 for i in s.replacements.index..end{
  let code=s.armor_ids[slot][i];
  if i as u32==base.armor[slot]||code&0x8000!=0||armor::ARMOR[code as usize].slots<used{continue;}
  let mut trial=base;trial.armor[slot]=i as u32;
  if best.as_ref().is_some_and(|b|priority(b)>=priority(&trial)){continue;}
  if (0..pages(s)).any(|j|s.result_weapons[j]==node&&s.results[j].is_some_and(|r|r.armor==trial.armor&&r.charm==trial.charm&&signature(&evaluate(s,&r))==signature(&original))){continue;}
  if let Some(candidate)=fit_swap(s,trial,&original){best=Some(candidate);}
 }
 if end<n{s.replacements.index=end;s.replacements.best=best;return true;}
 if let Some(r)=best{
  let at=pages(s);s.results[at]=Some(r);s.result_weapons[at]=node;
  s.replacements.parents[s.replacements.count]=parent;s.replacements.count+=1;
 }
 s.replacements.task+=1;s.replacements.index=0;s.replacements.best=None;true
}
pub fn armor_id(slot:usize)->Option<usize>{let s=state();if !s.show_results{return None;}let r=displayed(s)?;Some((s.armor_ids[slot][r.armor[slot]as usize]&0x7fff)as usize)}
pub fn jewel_id(index:usize)->usize{(state().jewel_ids[index]&0x7fff)as usize}
pub fn pending_wishes()->usize{let armor=(0..5).filter_map(armor_id).filter(|&id|!owns(id)&&!crate::wishlist::contains(crate::wishlist::ARMOR_BASE+id,0)).count();
 #[cfg(target_arch="arm")]return armor+usize::from(result_weapon_node().is_some_and(|n|Some(n)!=actual_weapon_node()&&!crate::wishlist::contains(n,0)));
 #[cfg(not(target_arch="arm"))]armor
}
pub fn add_missing(){browse();let(mut added,mut listed,mut owned)=(0,0,0);let mut failed=false;
 for slot in 0..5{if let Some(id)=armor_id(slot){let node=crate::wishlist::ARMOR_BASE+id;
  if owns(id){owned+=1;}else if crate::wishlist::contains(node,0){listed+=1;}else{crate::wishlist::toggle(node,0);if crate::wishlist::failed(){failed=true;break;}added+=1;}
 }}
 #[cfg(target_arch="arm")]if !failed{if let Some(node)=result_weapon_node().filter(|n|Some(*n)!=actual_weapon_node()){if crate::wishlist::contains(node,0){listed+=1;}else{crate::wishlist::toggle(node,0);if crate::wishlist::failed(){failed=true;}else{added+=1;}}}}
 mutable().wish_report=Some((added,listed,owned,failed));
}
pub const SKILL_PAGE:usize=24;pub const POINTS_PAGE:usize=8;pub const EFFECT_PAGE:usize=16;
pub fn show_effect(id:usize){if id>=data::ACTIVATIONS.len(){return;}browse();let s=mutable();s.effect=Some(id);s.effect_line=0;s.effect_lines=0;}
pub fn effect_lines(count:usize){let s=mutable();s.effect_lines=count;s.effect_line=s.effect_line.min(count.saturating_sub(EFFECT_PAGE));}
fn scroll_effect(down:bool,amount:usize){let s=mutable();s.effect_line=if down{s.effect_line.saturating_add(amount).min(s.effect_lines.saturating_sub(EFFECT_PAGE))}else{s.effect_line.saturating_sub(amount)};}
pub fn input(u:&mut Ui,p:u32){
 if state().show_results&&p&(1<<2)!=0{run_toggle();return;}
 if state().effect.is_some(){if p&(1<<15)!=0{scroll_effect(true,1);}if p&(1<<13)!=0{scroll_effect(false,1);}if p&(1<<14)!=0{scroll_effect(true,EFFECT_PAGE);}if p&(1<<12)!=0{scroll_effect(false,EFFECT_PAGE);}return;}
if state().show_results&&p&((1<<8)|(1<<9))!=0{browse_build(p&(1<<9)!=0);return;}
if p&((1<<12)|(1<<13)|(1<<14)|(1<<15)|1|(1<<5))!=0&&state().show_results{browse();}
 if state().skills{let s=mutable();if p&(1<<15)!=0{s.skill_row=(s.skill_row+1).min(s.skill_count.saturating_sub(1));}if p&(1<<13)!=0{s.skill_row=s.skill_row.saturating_sub(1);}if p&(1<<12)!=0{s.skills=false;return;}if p&(1<<14)!=0{browse_build(true);return;}if p&1!=0{let tree=s.skill_rows[s.skill_row];if let Some(id)=activation(tree,s.totals.points[tree as usize]){show_effect(id);}}return;}
 if state().jewels{
 let s=mutable();let count=displayed(s).map_or(0,|r|r.jewel_count as usize);
 if p&(1<<15)!=0{s.jewel_row=(s.jewel_row+1).min(count.saturating_sub(1));}if p&(1<<13)!=0{s.jewel_row=s.jewel_row.saturating_sub(1);}
 if p&(1<<14)!=0{s.jewel_row=(s.jewel_row+11).min(count.saturating_sub(1));}if p&(1<<12)!=0{s.jewel_row=s.jewel_row.saturating_sub(11);}
 if p&1!=0{open_jewel(u,s.jewel_row);}return;
 }if state().show_results{
 if p&(1<<12)!=0&&!state().skills{browse_build(false);return;}let s=mutable();if s.piece==7{if p&(1<<14)!=0{browse_build(true);return;}if p&(1<<12)!=0{s.result=s.result.saturating_sub(1);}if p&(1<<15)!=0{s.piece=0;}return;}if p&(1<<14)!=0&&s.count>0{s.skills=true;s.skill_row=0;return;}if p&(1<<15)!=0{s.piece=(s.piece+1).min(6);}if p&(1<<13)!=0{s.piece=if s.piece==0{7}else{s.piece-1};}
 if p&(1<<4)!=0{show_skills();return;}
 if p&1!=0{if state().piece==6{open_weapon(u);}else if state().piece==5{#[cfg(target_arch="arm")]show_skills();#[cfg(not(target_arch="arm"))]show_jewels();}else if let Some(id)=armor_id(state().piece){crate::enter(u,crate::catalog::ENTRIES.len()+id);}}
 if p&(1<<5)!=0{add_missing();}if p&(1<<2)!=0{run_toggle();}
 }else{if p&(1<<14)!=0{u.selected=(u.selected+12).min(u.count.saturating_sub(1));}if p&(1<<12)!=0{u.selected=u.selected.saturating_sub(12);}if p&(1<<4)!=0&&u.count>0{show_effect(u.results[u.selected]as usize);return;}if p&(1<<15)!=0&&u.count>0{u.selected=(u.selected+1).min(u.count-1);}if p&(1<<13)!=0{u.selected=u.selected.saturating_sub(1);}if p&1!=0&&u.count>0{toggle(u.results[u.selected]as usize);}if p&(1<<2)!=0{start();}}
}

pub fn browse_build(next:bool){let s=state();if s.count==0{return;}select_result(if next{s.result.saturating_add(1)}else{s.result.saturating_sub(1)});}
pub fn select_result(index:usize){browse();let s=mutable();s.result=index.min(pages(s).saturating_sub(1));
 #[cfg(target_arch="arm")]show_result_weapon(s);
}
pub fn page(u:&mut Ui,down:bool){if state().effect.is_some(){scroll_effect(down,EFFECT_PAGE);}else if state().skills{let s=mutable();s.skill_row=if down{(s.skill_row+POINTS_PAGE).min(s.skill_count.saturating_sub(1))}else{s.skill_row.saturating_sub(POINTS_PAGE)};}else if state().jewels{let s=mutable();let count=displayed(s).map_or(0,|r|r.jewel_count as usize);s.jewel_row=if down{(s.jewel_row+11).min(count.saturating_sub(1))}else{s.jewel_row.saturating_sub(11)};}else if state().show_results{let s=state();select_result(if down{s.result.saturating_add(1)}else{s.result.saturating_sub(1)});}else{u.selected=if down{u.selected.saturating_add(SKILL_PAGE).min(u.count.saturating_sub(1))}else{u.selected.saturating_sub(SKILL_PAGE)};}}

/// High bits label incomplete source coverage without discarding candidates.
pub fn unverified()->bool{let s=state();let Some(r)=displayed(s)else{return false;};(0..5).any(|slot|s.armor_ids[slot][r.armor[slot]as usize]&0x8000!=0)||r.jewels[..r.jewel_count as usize].iter().any(|p|s.jewel_ids[p.jewel as usize]&0x8000!=0)}
pub fn show_jewels(){browse();let s=mutable();s.jewels=true;s.jewel_row=0;}
pub fn open_weapon(u:&mut Ui){browse();if let Some(node)=result_weapon_node(){crate::enter_weapon(u,node);}else{show_skills();}}
pub fn open_jewel(u:&mut Ui,index:usize){let s=state();if let Some(p)=displayed(s).and_then(|r|r.jewels.get(index).filter(|_|index<r.jewel_count as usize)){let id=jewel_id(p.jewel as usize);crate::enter(u,data::DECO[id].entry as usize);}}

fn id(s:&State,r:&solver::Solution,slot:usize)->usize{(s.armor_ids[slot][r.armor[slot]as usize]&0x7fff)as usize}
fn evaluate(s:&State,r:&solver::Solution)->skills::Totals{
 let mut e=skills::Evaluator::new();let mut torso=0;
 for slot in 0..5{let a=&armor::ARMOR[id(s,r,slot)];for &(tree,p)in &armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize]{let tree=data::ARMOR_TREES[tree as usize];e.add(slot,tree,i16::from(p));if slot!=1&&tree==data::TORSO_UP{torso+=1;}}}
 if r.charm>0{for p in player::snapshot().charms[r.charm as usize-1].skills{if p.tree!=0{e.add(5,p.tree,i16::from(p.points));}}}
 for p in &r.jewels[..r.jewel_count as usize]{let d=&data::DECO[(s.jewel_ids[p.jewel as usize]&0x7fff)as usize];for &(tree,v)in &data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize]{e.add(p.gear as usize,tree,i16::from(v));}}
 e.set_torso_count(torso);e.finish()
}
fn slots_for(s:&State,r:&solver::Solution)->([u8;7],[u8;7]){let mut capacity=[0;7];let mut used=[0;7];for slot in 0..5{capacity[slot]=armor::ARMOR[id(s,r,slot)].slots;}if r.charm>0{capacity[5]=player::snapshot().charms[r.charm as usize-1].slots;}capacity[6]=s.weapon_slots;for p in &r.jewels[..r.jewel_count as usize]{used[p.gear as usize]+=data::DECO[(s.jewel_ids[p.jewel as usize]&0x7fff)as usize].slots;}(capacity,used)}
pub fn slots()->([u8;7],[u8;7]){let s=mutable();
 #[cfg(target_arch="arm")]show_result_weapon(s);
displayed(s).map(|r|slots_for(s,r)).unwrap_or(([0;7],[0;7]))}
fn rank(s:&State,r:&solver::Solution)->[u32;12]{rank_with_totals(s,r,&evaluate(s,r))}
// Preview may supply weapon priorities; absent a profile, preserve released ranking. Unknown source coverage
// must not veto every jewel; those builds keep the explicit unverified label.
fn rank_with_totals(s:&State,r:&solver::Solution,all:&skills::Totals)->[u32;12]{let mut unknown=0;let mut missing=0;let mut defense=0;for slot in 0..5{unknown+=u32::from(s.armor_ids[slot][r.armor[slot]as usize]&0x8000!=0);missing+=u32::from(!owns_in(s,id(s,r,slot)));defense+=u32::from(armor::ARMOR[id(s,r,slot)].defense);}for p in &r.jewels[..r.jewel_count as usize]{unknown+=u32::from(s.jewel_ids[p.jewel as usize]&0x8000!=0);}
 let (negative,active,tiers,_,_,excess)=quality(all);let priority=priority_key(s,all,negative,active,tiers);let mut priority=defense_priority(priority,defense);
 if s.goal_count==0&&s.offense.is_some(){priority[2..].rotate_right(1);}
 let(c,u)=slots_for(s,r);let total=c.iter().map(|&v|u32::from(v)).sum::<u32>();let used=u.iter().map(|&v|u32::from(v)).sum::<u32>();[priority[0],priority[1],priority[2],priority[3],priority[4],priority[5],priority[6],unknown,excess,used,21-(total-used),missing]
}
/// Count only the strongest activation per tree; intermediate points guide the
/// bounded spare-slot search but never outrank an actual active skill.
fn quality(all:&skills::Totals)->(u32,u32,u32,u32,u32,u32){
 let mut positive=[0i16;206];let mut next=[i16::MAX;206];let mut negatives=[false;206];
 for a in data::ACTIVATIONS{if !applicable(a.tree){continue;}let tree=a.tree as usize;let p=all.points[tree];
  if a.points<0&&all.present[tree]&&p<=i16::from(a.points){negatives[tree]=true;}
  if a.points>0{let threshold=i16::from(a.points);if p>=threshold{positive[tree]=positive[tree].max(threshold);}else{next[tree]=next[tree].min(threshold);}}
 }
 let mut active=0;let mut tiers=0;let mut near=0;let mut sum=0;let mut excess=0;
 for tree in 1..206{if positive[tree]>0{active+=1;tiers+=positive[tree]as u32;excess+=u32::from(skills::tier_score(all.points[tree],positive[tree],core::iter::once(positive[tree])).1);}
  if next[tree]!=i16::MAX&&all.points[tree]>0{let progress=all.points[tree]as u32*1000/next[tree]as u32;near=near.max(progress);sum+=progress;}
 }
 (negatives.iter().filter(|&&v|v).count()as u32,active,tiers,near,sum,excess)
}
fn bonus_score(s:&State,r:&mut solver::Solution)->Option<[u32;13]>{
 if s.joint{let(capacity,used)=slots_for(s,r);if(0..7).any(|i|used[i]>capacity[i]){return None;}}
 let all=evaluate(s,r);if s.goal_count==0&&s.offense.is_some()&&damage_metrics(s,&all).is_none(){return None;}
 for id in s.focus.into_iter().chain(s.focus_extra).chain(s.focus_third).chain(s.focus_fourth){let a=&data::ACTIVATIONS[id];if all.points[a.tree as usize]<i16::from(a.points){return None;}}
 for i in 0..s.goal_count{let a=&data::ACTIVATIONS[s.goals[i]];let p=all.points[a.tree as usize];if a.points>0&&p<i16::from(a.points)||a.points<0&&p>i16::from(a.points){return None;}r.totals[i]=i32::from(p);}
 let (_,_,_,near,sum,excess)=quality(&all);let ranked=rank_with_totals(s,r,&all);let priority=[ranked[0],ranked[1],ranked[2],ranked[3],ranked[4],ranked[5]];
 // Required skills are hard minima, not a reason to stop improving damage.
 // Follow marginal damage toward the next tier before unrelated partial skills.
 let recommended=s.priority.map(|p|p.progress(&all,data::ACTIVATIONS.iter().filter(|a|applicable(a.tree)).map(|a|(a.tree,a.points))));
 let (near,sum)=if let Some(w)=s.offense{(crate::set_offense::progress(w,&all.points),recommended.unwrap_or(sum))}else{(recommended.unwrap_or(near),if recommended.is_some(){0}else{sum})};
 Some([priority[0],priority[1],priority[2],priority[3],priority[4],priority[5],u32::MAX-near,u32::MAX-sum,ranked[6],ranked[7],excess,ranked[9],ranked[10]])
}

// Partial progress is useful inside refinement, but never consumes slots in
// published results. Preserve every activated tier (including negative skills).
fn trim_jewels(s:&State,r:&mut solver::Solution){
 let target=signature(&evaluate(s,r));let mut at=0;
 while at<r.jewel_count as usize{
  let mut candidate=*r;let n=candidate.jewel_count as usize;
  candidate.jewels.copy_within(at+1..n,at);candidate.jewel_count-=1;
  let totals=evaluate(s,&candidate);let goals_ok=!s.joint||s.goals[..s.goal_count].iter().all(|&id|{let a=&data::ACTIVATIONS[id];let p=totals.points[a.tree as usize];if a.points>0{p>=i16::from(a.points)}else{p<=i16::from(a.points)}});
  if goals_ok&&signature(&totals)==target{*r=candidate;}else{at+=1;}
 }
 let all=evaluate(s,r);for i in 0..s.goal_count{r.totals[i]=i32::from(all.points[data::ACTIVATIONS[s.goals[i]].tree as usize]);}
}

fn signature(all:&skills::Totals)->[i8;206]{skills::skill_signature(&all.points,data::ACTIVATIONS.iter().filter(|a|applicable(a.tree)).map(|a|(a.tree,a.points)))}
pub fn applicable(tree:u8)->bool{player::snapshot().hunter!=Some(0)||!(45..=69).contains(&tree)}
fn stop_search(s:&mut State,now:f64)->bool{
 let Some(mut reason)=s.search.poll(now)else{return false;};if s.search.elapsed>=skills::SEARCH_SECONDS{reason=skills::SearchStop::Time;}if reason==skills::SearchStop::Variations&&(s.owned_seed||s.verified_seed||s.joint){return false;}if reason==skills::SearchStop::Variations&&s.goal_count==0&&s.offense.is_some()&&s.focus_task<=s.damage_focuses{if s.search.elapsed<skills::SEARCH_SECONDS{return false;}reason=skills::SearchStop::Time;}s.phase=Phase::Paused;
 s.status=if s.joint{if s.count==0{"60-second joint search finished without a matching build. Y continues."}else{"60-second joint search finished. Best suggestions found; Y continues."}}else{match reason{skills::SearchStop::Variations=>if s.goal_count==0&&s.offense.is_some(){"Found 5 different damage profiles. Y continues."}else{"Found 5 different active-skill combinations. Y continues."},skills::SearchStop::Time=>if s.count==0{"60-second search finished without a build. Y continues from this point."}else{"60-second search finished. Best variations so far; Y continues."}}};true
}
// Exhaustive solver passes can still return a dominated physical charm. Do not
// publish it just because the better charm was outside that pass's projection.
fn upgrade_owned_charm(s:&State,r:&mut solver::Solution)->bool{
 if r.charm==0{return false;}
 let player=player::snapshot();let mut changed=false;let mut all=evaluate(s,r);
 for i in 0..player.charm_count{
  let old=player.charms[r.charm as usize-1];let new=player.charms[i];
  let rows=|a:player::Charm|a.skills.map(|k|(k.tree,k.points));
  if !skills::charm_dominates(new.slots,rows(new),old.slots,rows(old))||
   (skills::charm_dominates(old.slots,rows(old),new.slots,rows(new))&&i>=r.charm as usize-1){continue;}
  let mut candidate=*r;candidate.charm=i as u32+1;
  let totals=evaluate(s,&candidate);
  // Validate complete native arithmetic, including wrapping, chest copying,
  // Skill +2 and Double Talisman. More raw points must not reduce any total.
  if totals.points.iter().zip(all.points.iter()).any(|(new,old)|new<old){continue;}
  if s.goals[..s.goal_count].iter().any(|&id|{let a=&data::ACTIVATIONS[id];let p=totals.points[a.tree as usize];if a.points>0{p<i16::from(a.points)}else{p>i16::from(a.points)}}){continue;}
  *r=candidate;all=totals;changed=true;
 }
 if changed{for i in 0..s.goal_count{r.totals[i]=i32::from(all.points[data::ACTIVATIONS[s.goals[i]].tree as usize]);}}
 changed
}
// Explore chest copies together. Two copies can reach a tier even if neither
// single swap helps. Keep chest jewels fixed and relocate displaced jewels.
fn torso_variants(s:&mut State,base:solver::Solution){
 let mut choices=[None;5];
 for slot in [0,2,3,4]{
  choices[slot]=(0..s.armor_count[slot]as usize).filter(|&i|{
   let code=s.armor_ids[slot][i];if code&0x8000!=0{return false;}
   let a=&armor::ARMOR[code as usize];
   armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize].iter().any(|&(t,_)|data::ARMOR_TREES[t as usize]==data::TORSO_UP)
  }).max_by_key(|&i|armor::ARMOR[s.armor_ids[slot][i]as usize].defense);
 }
 let original=evaluate(s,&base);
 'subset:for mask in 1..16{
  let mut r=base;
  for (bit,k) in [0,2,3,4].into_iter().enumerate(){
   if mask&(1<<bit)==0{continue;}
   let Some(i)=choices[k]else{continue 'subset;};
   if i as u32==r.armor[k]{continue 'subset;}
   r.armor[k]=i as u32;
  }
  let (cap,mut used)=slots_for(s,&r);
  for jewel in &mut r.jewels[..r.jewel_count as usize]{
   let k=jewel.gear as usize;if used[k]<=cap[k]{continue;}
   let size=data::DECO[(s.jewel_ids[jewel.jewel as usize]&0x7fff)as usize].slots;
   let Some(to)=(0..7).filter(|&i|i!=1&&used[i]+size<=cap[i]).min_by_key(|&i|cap[i]-used[i])else{continue 'subset;};
   used[k]-=size;used[to]+=size;jewel.gear=to as u8;
  }
  let totals=evaluate(s,&r);
  if data::ACTIVATIONS.iter().any(|a|{
   let i=a.tree as usize;let n=i16::from(a.points);
   if n>0{original.points[i]>=n&&totals.points[i]<n}else{original.points[i]>n&&totals.points[i]<=n}
  }){continue;}
  trim_jewels(s,&mut r);
  let score=rank(s,&r);if score<s.ranks[0]{insert_result(s,r,score);}
 }
}
fn retain(s:&mut State,r:solver::Solution,score:[u32;12]){
 let old=s.results[0];
 insert_result(s,r,score);
 if !s.joint&&s.goal_count==0&&s.offense.is_some()&&s.results[0]!=old{
  if let Some(best)=s.results[0]{torso_variants(s,best);}
 }
}
fn insert_result(s:&mut State,mut r:solver::Solution,mut score:[u32;12]){
 if upgrade_owned_charm(s,&mut r){score=rank(s,&r);}
 let key=signature(&evaluate(s,&r));let weapon=if s.joint{s.search_weapon}else{s.equipped_weapon.filter(|&(_,element,status,slots)|slots==s.weapon_slots&&s.priority.is_none_or(|p|p.element==element&&p.status==status)).map(|w|w.0)}.map_or(NO_WEAPON,|v|v as u16);
 let viewed=if s.view_pinned&&s.result<s.count{s.results[s.result].map(|r|(r,s.result_weapons[s.result]))}else{None};
 // The weapon identity is part of a joint suggestion and of a pinned view.
 // Preserve an immediately usable set alongside a higher-defense crafting option.
 let access=|r:&solver::Solution|((0..5).all(|k|owns_in(s,id(s,r,k))),
  (0..5).any(|k|s.armor_ids[k][r.armor[k]as usize]&0x8000!=0)||
  r.jewels[..r.jewel_count as usize].iter().any(|p|s.jewel_ids[p.jewel as usize]&0x8000!=0));
 let class=access(&r);
 let previous=(0..s.count).find(|&i|(!s.joint||s.result_weapons[i]==weapon)&&s.results[i].is_some_and(|old|access(&old)==class&&signature(&evaluate(s,&old))==key));
 if let Some(i)=previous{if s.ranks[i]<=score{return;}for j in i..s.count-1{s.results[j]=s.results[j+1];s.ranks[j]=s.ranks[j+1];s.result_weapons[j]=s.result_weapons[j+1];}s.count-=1;}
 let at=(0..s.count).find(|&i|score<s.ranks[i]).unwrap_or(s.count);if at==LIMIT{return;}let end=s.count.min(LIMIT-1);
 for j in(at..end).rev(){s.results[j+1]=s.results[j];s.ranks[j+1]=s.ranks[j];s.result_weapons[j+1]=s.result_weapons[j];}
 s.results[at]=Some(r);s.ranks[at]=score;s.result_weapons[at]=weapon;s.count=(s.count+1).min(LIMIT);
 s.result=viewed.and_then(|(old,node)|(0..s.count).find(|&i|s.results[i]==Some(old)&&s.result_weapons[i]==node).or_else(||if node==weapon&&signature(&evaluate(s,&old))==key{Some(at)}else{None})).unwrap_or(s.result.min(s.count-1));
 if previous.is_none(){if let Some(w)=s.offense.filter(|_|s.goal_count==0){if let Some(m)=crate::set_offense::metrics(w,&evaluate(s,&r).points){let baseline=crate::set_offense::metrics(w,&[0;206]).map_or(0,|v|v.score);if m.score>baseline{let mut damage=[0i8;206];for (n,v)in [m.score,(m.weak_raw*1000.0)as u32,(m.weak_element*1000.0)as u32].iter().enumerate(){for(i,b)in v.to_le_bytes().iter().enumerate(){damage[n*4+i]=*b as i8;}}s.search.observe(damage);}}}else{s.search.observe(key);}}
}

pub fn activation(tree:u8,p:i16)->Option<usize>{let mut selected=None;for(i,a)in data::ACTIVATIONS.iter().enumerate(){if a.tree==tree&&((a.points>0&&p>=i16::from(a.points))||(a.points<0&&p<=i16::from(a.points))){if selected.is_none_or(|old:usize|a.points.abs()>data::ACTIVATIONS[old].points.abs()){selected=Some(i);}}}selected}
fn active(tree:u8,p:i16)->bool{applicable(tree)&&(activation(tree,p).is_some()||tree==data::TORSO_UP&&p>0)}
pub fn skill_name(tree:u8)->&'static str{let p=state().totals.points[tree as usize];activation(tree,p).map(|i|data::ACTIVATIONS[i].name).unwrap_or(if tree==data::TORSO_UP&&p>0{"Torso Up"}else{"Not active"})}
pub fn target(tree:u8)->Option<i8>{let s=state();s.goals[..s.goal_count].iter().map(|&i|&data::ACTIVATIONS[i]).find(|a|a.tree==tree).map(|a|a.points)}
pub fn refresh_summary(){let s=mutable();
 #[cfg(target_arch="arm")]show_result_weapon(s);
 let Some(r)=displayed(s).copied()else{return;};let weapon=s.result_weapons[s.result];if s.cached==Some(r)&&s.cached_weapon==weapon{return;}s.wish_report=None;s.totals=evaluate(s,&r);s.cached=Some(r);s.cached_weapon=weapon;s.skill_count=0;s.active_count=0;
 for tree in 1..206{if s.totals.present[tree]&&s.totals.points[tree]!=0{s.skill_rows[s.skill_count]=tree as u8;s.skill_count+=1;if tree!=data::TORSO_UP as usize&&s.totals.points[tree]>0&&active(tree as u8,s.totals.points[tree]){s.active_count+=1;}}}
 let goals=s.goals;let n=s.goal_count;let points=s.totals.points;s.skill_rows[..s.skill_count].sort_unstable_by_key(|&tree|{let requested=goals[..n].iter().any(|&i|data::ACTIVATIONS[i].tree==tree);let p=points[tree as usize];(if requested{0}else if active(tree,p)&&p<0{1}else if active(tree,p){2}else{3},tree)});s.skill_row=s.skill_row.min(s.skill_count.saturating_sub(1));
}
pub fn show_skills(){browse();refresh_summary();let s=mutable();s.skills=true;s.skill_row=0;}

#[cfg(target_arch="arm")]
pub fn saved_build()->Option<crate::set_saved::Saved>{
 refresh_summary();let s=state();if !s.show_results{return None;}let r=displayed(s)?;let mut out=crate::set_saved::Saved::new();
 let mut name=crate::Text::new();for(i,&goal)in s.goals[..s.goal_count].iter().enumerate(){let _=core::fmt::Write::write_fmt(&mut name,format_args!("{}{}",if i==0{""}else{" + "},data::ACTIVATIONS[goal].name));}
 if name.str().is_empty(){let _=core::fmt::Write::write_str(&mut name,"Saved build");}let mut end=name.str().len().min(48);while !name.str().is_char_boundary(end){end-=1;}out.set_name(&name.str()[..end]).ok()?;
 for slot in 0..5{out.armor[slot]=armor::ARMOR[id(s,r,slot)].key;}
 if r.charm>0{let c=&player::snapshot().charms[r.charm as usize-1];out.charm_box=c.box_index;out.charm_slots=c.slots;for i in 0..2{out.charm_trees[i]=c.skills[i].tree;out.charm_points[i]=c.skills[i].points;}}
 out.jewel_count=r.jewel_count;for(i,p)in r.jewels[..r.jewel_count as usize].iter().enumerate(){out.jewels[i]=crate::set_saved::SavedJewel{native:data::DECO[jewel_id(p.jewel as usize)].native,gear:p.gear};}
 out.goal_count=s.goal_count as u8;for(i,&goal)in s.goals[..s.goal_count].iter().enumerate(){out.goal_trees[i]=data::ACTIVATIONS[goal].tree;out.goal_points[i]=data::ACTIVATIONS[goal].points;}
 let p=s.priority.unwrap_or_else(crate::set_workbench::profile);out.weapon=[p.weapon,p.element,p.status,s.weapon_slots];out.weapon_key=result_weapon_node().map_or(0,|node|crate::weapon_data::WEAPONS[node].key);Some(out)
}
#[cfg(target_arch="arm")]
pub fn restore_goals(build:&crate::set_saved::Saved){let s=mutable();s.goal_count=0;s.goals.fill(usize::MAX);for i in 0..build.goal_count as usize{if let Some(id)=data::ACTIVATIONS.iter().position(|a|a.tree==build.goal_trees[i]&&a.points==build.goal_points[i]){s.goals[s.goal_count]=id;s.goal_count+=1;}}}
#[cfg(target_arch="arm")]
pub fn restore_saved(build:&crate::set_saved::Saved)->bool{
 if build.validate().is_err()||!capture(mutable()){return false;}let mut ids=[0usize;5];let player=player::snapshot();
 for slot in 0..5{let Some(id)=armor::ARMOR.iter().position(|a|a.key==build.armor[slot]&&a.slot as usize==slot&&(a.hunter==2||Some(a.hunter)==player.hunter)&&(a.gender==2||Some(a.gender)==player.gender))else{return false;};ids[slot]=id;}
 let charm=if build.charm_box==65535{0}else{let Some(i)=player.charms[..player.charm_count].iter().position(|c|c.slots==build.charm_slots&&(0..2).all(|i|c.skills[i].tree==build.charm_trees[i]&&c.skills[i].points==build.charm_points[i]))else{return false;};i as u32+1};
 let mut r=solver::Solution{armor:[0;5],charm,jewels:[solver::Placement::default();solver::MAX_JEWELS],jewel_count:build.jewel_count,totals:[0;6]};
 for(i,j)in build.jewels[..build.jewel_count as usize].iter().enumerate(){let Some(id)=data::DECO.iter().position(|d|d.native==j.native)else{return false;};r.jewels[i]=solver::Placement{jewel:id as u32,gear:j.gear};}
 let s=mutable();for slot in 0..5{s.armor_count[slot]=1;s.armor_ids[slot][0]=ids[slot]as u16|if owns_in(s,ids[slot]){0}else{0x8000};}
 s.jewel_count=data::DECO.len();for i in 0..s.jewel_count{s.jewel_ids[i]=i as u16|0x8000;}
 s.joint=false;s.weapon_slots=build.weapon[3];s.priority=Some(skills::PriorityProfile::new(build.weapon[0],build.weapon[1],build.weapon[2]));
 let saved_node=if build.weapon_key==0{None}else{let Some(node)=crate::weapon_data::WEAPONS.iter().position(|w|w.key==build.weapon_key)else{return false;};if crate::world::TREE[node].kind!=build.weapon[0]{return false;}Some(node)};
 if let Some(node)=saved_node{
  // Exact identity can outlive incomplete offensive metadata. Preserve such
  // saved builds with unavailable EFR instead of inventing missing affinity.
  let native_slots=crate::weapon_data::WEAPONS[node].stats.iter().find(|&&(k,_)|k=="Slots").and_then(|&(_,v)|v.parse::<u8>().ok().or_else(||if !v.is_empty()&&v.chars().all(|c|matches!(c,'-'|'―')){Some(0)}else{None}));
  if native_slots!=Some(build.weapon[3]){return false;}
  s.equipped_weapon=Some((node,build.weapon[1],build.weapon[2],build.weapon[3]));s.search_weapon=Some(node);capture_offense(s);
 }else{capture_offense(s);}
 let(c,u)=slots_for(s,&r);if (0..7).any(|i|u[i]>c[i]){return false;}
 s.results.fill(None);s.result_weapons.fill(NO_WEAPON);s.result_weapons[0]=saved_node.or_else(||s.equipped_weapon.filter(|&(_,element,status,slots)|slots==s.weapon_slots&&element==build.weapon[1]&&status==build.weapon[2]&&s.offense.is_some()).map(|w|w.0)).map_or(NO_WEAPON,|v|v as u16);s.results[0]=Some(r);s.count=1;s.result=0;s.show_results=true;s.cached=None;s.phase=Phase::Complete;s.status="Saved build. Run a new search to verify current progression.";
 restore_goals(build);refresh_summary();true
}
#[cfg(target_arch="arm")]
pub fn saved_totals(build:&crate::set_saved::Saved)->Option<skills::Totals>{
 let mut e=skills::Evaluator::new();let mut torso=0;
 for slot in 0..5{let a=armor::ARMOR.iter().find(|a|a.key==build.armor[slot]&&a.slot as usize==slot)?;for &(tree,p)in &armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize]{let tree=data::ARMOR_TREES[tree as usize];e.add(slot,tree,i16::from(p));if slot!=1&&tree==data::TORSO_UP{torso+=1;}}}
 if build.charm_box!=65535{for i in 0..2{e.add(5,build.charm_trees[i],i16::from(build.charm_points[i]));}}
 for p in &build.jewels[..build.jewel_count as usize]{let d=data::DECO.iter().find(|d|d.native==p.native)?;for &(tree,value)in &data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize]{e.add(p.gear as usize,tree,i16::from(value));}}
 e.set_torso_count(torso);Some(e.finish())
}
#[cfg(target_arch="arm")]
pub fn scroll_summary(down:bool){let s=mutable();s.skills=true;s.skill_row=if down{(s.skill_row+POINTS_PAGE).min(s.skill_count.saturating_sub(1))}else{s.skill_row.saturating_sub(POINTS_PAGE)};}

pub fn focus_skill(index:usize){browse();refresh_summary();let s=mutable();s.skills=true;s.skill_row=index.min(s.skill_count.saturating_sub(1));}

#[cfg(test)]mod automatic_regressions{
 #[test]fn equal_damage_prefers_longer_sharpness_over_sharpening_convenience(){
  let mut s=super::State::new();s.offense=Some(crate::set_offense::Weapon{raw:170,affinity:30,kind:6,sharp:[[0,0,0,0,14,2,0];3],elements:[(0,0);2]});s.priority=Some(crate::set_skills::PriorityProfile::new(6,0,0));
  let mut fast=crate::set_skills::Totals{points:[0;206],present:[true;206]};fast.points[34]=10;
  let mut long=crate::set_skills::Totals{points:[0;206],present:[true;206]};long.points[36]=10;
  assert!(super::priority_key(&s,&long,0,1,10)<super::priority_key(&s,&fast,0,1,10));
  fast.points[18]=20;
  assert!(super::priority_key(&s,&fast,0,2,30)<super::priority_key(&s,&long,0,1,10),"actual damage stays first");
 }

 #[test]fn recommendation_bucket_affects_automatic_ranking_and_seed_scan(){
  let mut local=super::State::new();let s=&mut local;s.goal_count=0;s.offense=Some(crate::set_offense::Weapon{raw:180,affinity:0,kind:0,sharp:[[0,0,0,0,10,0,0];3],elements:[(0,0);2]});
  let mut profile=crate::set_skills::PriorityProfile::new(0,0,0);profile.groups[2]=1;s.priority=Some(profile);
  let mut preferred=crate::set_skills::Totals{points:[0;206],present:[false;206]};preferred.points[2]=10;
  let plain=crate::set_skills::Totals{points:[0;206],present:[false;206]};
  assert!(super::priority_key(s,&preferred,0,1,10)<super::priority_key(s,&plain,0,0,0),"automatic EFR mode must respect primary skill priorities");
  s.focus_scan=3;s.focus_count=0;s.focus=None;super::scan_focus(s);
  assert_eq!(s.focus_scan,4,"a primary skill without generic EFR gain must still be inspected for a seed");
 }
 #[test]fn joint_ranking_compares_absolute_damage_and_only_the_matching_element(){
  let mut s=super::State::new();s.joint=true;s.joint_target=30;
  let all=crate::set_skills::Totals{points:[0;206],present:[false;206]};
  let mut w=crate::set_offense::Weapon{raw:100,affinity:0,kind:3,sharp:[[0,0,0,0,10,0,0];3],elements:[(30,10),(27,80)]};
  s.offense=Some(w);let m=crate::set_offense::metrics(w,&all.points).unwrap();let low=super::damage_index(&s,&all,m);
  w.elements[1]=(27,1);s.offense=Some(w);let m=crate::set_offense::metrics(w,&all.points).unwrap();assert_eq!(low,super::damage_index(&s,&all,m),"unselected fire must not improve the ice objective");
  w.raw=200;s.offense=Some(w);let m=crate::set_offense::metrics(w,&all.points).unwrap();assert!(super::damage_index(&s,&all,m)>low,"per-weapon relative baseline must not erase base raw differences");
  s.joint_target=255;assert_eq!(super::damage_index(&s,&all,m),super::absolute_damage_score(m.weak_raw,None),"raw and status targets never invent status damage");
 }
 #[test]fn joint_retention_and_pinning_include_the_weapon_identity(){
  let mut s=super::State::new();s.joint=true;s.search_weapon=Some(1);
  let r=crate::set_solver::Solution{armor:[0;5],charm:0,jewels:[crate::set_solver::Placement::default();crate::set_solver::MAX_JEWELS],jewel_count:0,totals:[0;6]};
  super::retain(&mut s,r,[2;12]);s.view_pinned=true;s.search_weapon=Some(2);super::retain(&mut s,r,[1;12]);
  assert_eq!(s.count,2,"equal armor and skills on different weapons are distinct suggestions");assert_eq!(&s.result_weapons[..2],&[2,1]);assert_eq!(s.result,1,"browsing must stay on the same weapon when results reorder");
 }
 #[test]fn joint_candidates_must_fit_their_actual_weapon_slots(){
  let mut s=super::State::new();s.joint=true;s.weapon_slots=0;
  let mut r=crate::set_solver::Solution{armor:[0;5],charm:0,jewels:[crate::set_solver::Placement::default();crate::set_solver::MAX_JEWELS],jewel_count:1,totals:[0;6]};r.jewels[0]=crate::set_solver::Placement{jewel:0,gear:6};
  assert!(super::bonus_score(&s,&mut r).is_none());s.weapon_slots=1;assert!(super::bonus_score(&s,&mut r).is_some());
 }

 #[test]fn joint_publication_keeps_required_skills_hard(){
  let mut s=super::State::new();s.joint=true;s.goals[0]=6;s.goal_count=1;
  let r=crate::set_solver::Solution{armor:[0;5],charm:0,jewels:[crate::set_solver::Placement::default();crate::set_solver::MAX_JEWELS],jewel_count:0,totals:[0;6]};
  super::publish_improvement(&mut s,r);assert_eq!(s.count,0,"an invalid required-skill incumbent must never be published");
  s.weapon_slots=1;s.jewel_ids[4]=4;let mut valid=r;valid.jewel_count=1;valid.jewels[0]=crate::set_solver::Placement{jewel:4,gear:6};super::publish_improvement(&mut s,valid);
  assert_eq!(s.count,1);assert_eq!(s.results[0].unwrap().jewel_count,1,"jewel trimming must preserve a required negative activation too");
 }

 #[test]fn all_priority_buckets_survive_and_defense_breaks_ties(){let p=[100,0,200,30,40,50];assert!(super::defense_priority(p,200)<super::defense_priority(p,60));assert!(super::defense_priority([100,0,200,30,40,49],60)<super::defense_priority(p,200));assert!(super::defense_priority([99,0,200,30,40,50],60)<super::defense_priority(p,200));}
 #[test]fn owned_warmup_never_replaces_the_available_pool(){let mut selected=[0;5];let all=[100,110,120,130,140];let owned=[3,4,5,6,7];assert!(super::owned_seed_pool(true,false,all,owned,&mut selected));assert_eq!(selected,owned);assert!(!super::owned_seed_pool(false,false,all,owned,&mut selected));assert_eq!(selected,all);assert!(!super::owned_seed_pool(true,false,all,[0,4,5,6,7],&mut selected));assert_eq!(selected,all);}
}

#[cfg(test)]mod startup_regressions{
 #[test]fn time_limit_still_stops_during_owned_bootstrap_after_five_profiles(){
  let s=super::mutable();s.search=crate::set_skills::SearchBudget::new();s.owned_seed=true;s.bootstrapping=true;s.phase=super::Phase::Searching;
  for n in 0..5{let mut key=[0;206];key[0]=n;s.search.observe(key);}s.search.poll(0.0);
  assert!(super::stop_search(s,60.1));assert_eq!(s.phase as u8,super::Phase::Paused as u8);
 }
 #[test]fn empty_search_publishes_a_valid_build_before_target_planning(){
  let mut u=crate::Ui::default();super::open(&mut u);super::mutable().goal_count=0;super::start();
  super::mutable().offense=Some(crate::set_offense::Weapon{raw:180,affinity:0,kind:6,sharp:[[0,0,0,0,10,0,0];3],elements:[(0,0);2]});
  for frame in 0..100{let clock=core::cell::Cell::new(0u64);super::tick_with_clock(frame as f64/30.0,||{let n=clock.get();clock.set(n+20000);n});if super::state().phase==super::Phase::Searching{break;}}
  assert_eq!(super::state().phase as u8,super::Phase::Searching as u8);
  assert!(super::state().count>0,"target planning must not withhold every valid automatic result");
  let s=super::state();let r=s.results[0].unwrap();assert_eq!(r.jewel_count,0);for slot in 0..5{assert!(r.armor[slot]<u32::from(s.armor_count[slot]));}
 }
}
#[cfg(test)]mod navigation_regressions{
 #[test]fn builds_are_reachable_with_triggers_and_panel_edges(){
  let mut u=crate::Ui::default();super::open(&mut u);super::start();for _ in 0..1000{super::tick();if super::state().count>0{break;}}
  let s=super::mutable();assert!(s.count>0);s.results[1]=s.results[0];s.count=2;s.result=0;s.skills=true;
  super::input(&mut u,1<<9);assert_eq!(super::state().result,1);assert!(super::state().skills);
  super::input(&mut u,1<<8);assert_eq!(super::state().result,0);
  super::input(&mut u,1<<14);assert_eq!(super::state().result,1);
  super::mutable().skills=false;super::mutable().piece=0;
  super::input(&mut u,1<<12);assert_eq!(super::state().result,0);
 }
}
#[cfg(test)]mod opening_quality_regressions{
 #[test]fn alternate_openings_survive_result_reordering_until_jewel_refinement(){
  let a=crate::set_solver::Solution{armor:[0;5],charm:0,jewels:[crate::set_solver::Placement::default();crate::set_solver::MAX_JEWELS],jewel_count:0,totals:[0;6]};let mut b=a;b.armor[0]=1;
  let mut results=[None;super::LIMIT];results[0]=Some(a);results[1]=Some(b);
  let frozen=super::opening_variants(&results,2);results.swap(0,1);
  assert_eq!(frozen[0],Some(a));assert_eq!(frozen[1],Some(b));assert_eq!(frozen[2],None);
 }
}
#[cfg(test)]mod live_browsing_regressions{
 #[test]fn moving_and_resuming_from_status_does_not_stop_search(){
  let mut u=crate::Ui::default();super::open(&mut u);super::start();let s=super::mutable();s.phase=super::Phase::Searching;s.progress=crate::armor_data::ARMOR.len()+crate::set_data::DECO.len();s.show_results=true;
  super::input(&mut u,1<<14);assert_eq!(super::state().phase as u8,super::Phase::Searching as u8);
  super::mutable().skills=true;super::input(&mut u,1<<2);assert_eq!(super::state().phase as u8,super::Phase::Paused as u8);
  super::input(&mut u,1<<2);assert_eq!(super::state().phase as u8,super::Phase::Searching as u8);
 }
}
