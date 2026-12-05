//! Passive target-only appraisal forecast. Timed path uses cached settings only.
use core::{cell::UnsafeCell,fmt::Write};
use crate::{charm_native as native,charm_rng::{self as rng,Rng,Batch,Target,Status},charm_targets as targets,charm_search::{Scanner,groups},Text};
use crate::charm_feedback::{self as feedback,Outcome};
use forge::{imgui,sys::imgui::ImVec2};
struct State{owner:u32,revision:u32,items:[u16;rng::MAX_CHARMS],len:usize,last:Rng,rate:f32,elapsed:f32,advances:u32,scan:Scanner,pinned:Option<Target>,matched:usize,page:usize,expanded:bool,input_lead_ms:f32,frame_seconds:f32,frames:u32,outcome:Option<Outcome>,result_seconds:f32,slow:crate::charm_slow::Slowdown,wall_last:u64,pace_last:u64}
impl State{const fn new()->Self{Self{owner:0,revision:0,items:[0;rng::MAX_CHARMS],len:0,last:Rng([0;4]),rate:60.0,elapsed:0.0,advances:0,scan:Scanner::empty(),pinned:None,matched:0,page:0,expanded:false,input_lead_ms:0.0,frame_seconds:1.0/60.0,frames:0,outcome:None,result_seconds:0.0,slow:crate::charm_slow::Slowdown::new(),wall_last:0,pace_last:0}}}
struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}
static STATE:Local=Local(UnsafeCell::new(State::new()));
fn distance(a:Rng,b:Rng)->Option<u32>{let mut r=a;for i in 0..8192{if r==b{return Some(i);}r.step();}None}
fn seconds(value:f32)->Text{let mut t=Text::new();let tenths=(value.max(0.0)*10.0)as u32;let _=write!(t,"{}.{}",tenths/10,tenths%10);t}
pub fn reset(){unsafe{let s=&mut*STATE.0.get();s.owner=0;s.pinned=None;s.slow.active=false;s.pace_last=0;s.wall_last=0;}}
fn clock()->u64{unsafe{let lo:u32;let hi:u32;core::arch::asm!("svc #0x1e",out("r0")lo,out("r1")hi,options(nostack));(u64::from(hi)<<32)|u64::from(lo)}}
fn update(s:&mut State,snap:&native::Snapshot,dt:f32,prefs:&targets::Preferences){
 let revision=targets::revision();let changed=s.owner!=snap.owner||s.revision!=revision||s.len!=snap.len||s.items[..snap.len]!=snap.items[..snap.len];
 if changed{*s=State::new();s.input_lead_ms=prefs.input_lead_ms as f32;s.owner=snap.owner;s.revision=revision;s.items=snap.items;s.len=snap.len;s.last=snap.rng;s.scan=Scanner::new(snap.rng,(s.rate as u32).max(2));}
 if let Some(n)=distance(s.last,snap.rng){s.advances=s.advances.saturating_add(n);}else{if let Some(t)=&mut s.pinned{t.status=Status::Lost;}s.scan=Scanner::new(snap.rng,(s.rate as u32).max(2));}
 if let Some(t)=&mut s.pinned{t.update(snap.rng);}s.last=snap.rng;
 s.frames+=1;s.elapsed+=dt;if s.elapsed>=0.5{s.frame_seconds=s.elapsed/s.frames as f32;s.frames=0;if s.advances>0{s.rate=(s.advances as f32/s.elapsed).clamp(1.0,1000.0);}s.advances=0;s.elapsed=0.0;}
 if !s.scan.sync(snap.rng,(s.rate as u32).max(2)){s.scan=Scanner::new(snap.rng,(s.rate as u32).max(2));}
 let horizon=((snap.seconds-1.0).max(0.0)*s.rate)as u32;s.scan.trim_deadline(horizon);
 if prefs.active_for(&snap.items[..snap.len]){let started=clock();for work in 0..128{if !s.scan.step(&snap.items[..snap.len],prefs,horizon){break;}if work%8==7&&clock().wrapping_sub(started)>=9_600{break;}}}
 if feedback::needs_next(s.pinned.map(|t|t.status)){s.pinned=None;}
 if s.pinned.is_none()&&s.scan.count>0{let hit=s.scan.rows[0];s.pinned=Some(Target::new(snap.rng,hit.state,hit.distance.max(0)as u32));s.matched=hit.index;s.page=0;}
}
fn charm_line(c:rng::Charm,part:usize)->Text{let mut t=Text::new();if matches!(c.item,357|358){let _=write!(t,"{}",if part==1{"Weapon result not predicted"}else if c.item==357{"Rustshard"}else{"Ancient Shard"});return t;}if part==0{let _=write!(t,"{} {:+}",crate::set_data::TREE_NAMES.get(c.trees[0]as usize).unwrap_or(&"Unknown"),c.points[0]);}else{if c.trees[1]!=0{let _=write!(t,"{} {:+}  ",crate::set_data::TREE_NAMES.get(c.trees[1]as usize).unwrap_or(&"Unknown"),c.points[1]);}let _=write!(t,"{} slots",c.slots);}t}
struct PanelText{bytes:[u8;768],len:usize}
impl PanelText{fn new()->Self{Self{bytes:[0;768],len:0}}fn str(&self)->&str{core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")}}
impl Write for PanelText{fn write_str(&mut self,text:&str)->core::fmt::Result{let mut n=text.len().min(767-self.len);while !text.is_char_boundary(n){n-=1;}self.bytes[self.len..self.len+n].copy_from_slice(&text.as_bytes()[..n]);self.len+=n;Ok(())}}
pub fn draw(dt:f32,click:Option<(f32,f32)>,pressed:u32){
 let Some(owner)=native::owner()else{return;};let s=unsafe{&mut*STATE.0.get()};
 if !crate::input::open(){crate::charm_panel::show(owner,false,"");reset();return;}
 let mut text=PanelText::new();let Some(snap)=native::snapshot()else{let _=write!(text,"Charm Sniper\nThis appraisal list is unsupported.\nAppraise normally before timeout.");crate::charm_panel::show(owner,true,text.str());return;};
 let now=clock();let wall_dt=if s.wall_last==0{dt}else{crate::charm_slow::wall_seconds(now.saturating_sub(s.wall_last))};let prefs=targets::preferences();update(s,&snap,wall_dt,&prefs);s.wall_last=now;
 let hit=|x:f32,y:f32,w:f32,h:f32|crate::charm_panel::hit(click,[x,y,w,h]);
 // Native UI navigation pins immediately; Confirm always belongs to Appraise.
 let g=groups(&s.scan.rows[..s.scan.count]);
 let group_index=|s:&State|g.rows[..g.count].iter().position(|group|group.indices[..group.count].iter().any(|&id|s.pinned.is_some_and(|t|t.state==s.scan.rows[id as usize].state)));
 if pressed&(1<<4)!=0||hit(0.0,221.0,310.0,17.0){s.expanded=!s.expanded;s.page=if s.expanded{s.matched/4}else{group_index(s).unwrap_or(0)/2};}
 let previous=pressed&(1<<6)!=0||hit(0.0,187.0,110.0,17.0);
 let next=pressed&(1<<7)!=0||hit(110.0,187.0,110.0,17.0);
 if s.expanded{
  let pages=(snap.len+3)/4;if previous{s.page=(s.page+pages-1)%pages;}else if next{s.page=(s.page+1)%pages;}
 }else if g.count>0{
  let mut choice=None;
  if previous||next{let current=group_index(s).unwrap_or(0);choice=Some(if next{(current+1)%g.count}else{(current+g.count-1)%g.count});}
  for slot in 0..2{let i=s.page*2+slot;if i<g.count&&hit(0.0,34.0+slot as f32*68.0,310.0,68.0){choice=Some(i);}}
  if let Some(i)=choice{let row=s.scan.rows[g.rows[i].indices[0]as usize];s.pinned=Some(Target::new(snap.rng,row.state,row.distance.max(0)as u32));s.matched=row.index;s.page=i/2;}
 }
 let was_slow=s.slow.active;let target=s.pinned.map(|t|t.state);let remaining=s.pinned.map_or(0,|t|t.remaining.saturating_sub(1));
 let slow=s.slow.update(target,remaining,s.rate,s.frame_seconds,snap.seconds,prefs.slowdown_enabled,prefs.slowdown_fps,prefs.slowdown_window_ms,now);
 if slow!=was_slow{s.rate=if slow{s.slow.slow_rate}else{s.slow.normal_rate};s.elapsed=0.0;s.advances=0;s.frames=0;s.frame_seconds=if slow{1.0/prefs.slowdown_fps as f32}else{s.slow.normal_frame};s.pace_last=now;}
 if let Some(i)=group_index(s){let _=write!(text,"<COL FFFF50FF>Charm Sniper</COL> — desired {}/{}\n",i+1,g.count);}else{let _=write!(text,"<COL FFFF50FF>Charm Sniper</COL>\n");}
 if let Some(t)=s.pinned{let eta=t.remaining.saturating_sub(1)as f32/s.rate;if eta<=s.input_lead_ms/1000.0{let _=write!(text,"<COL 56FF56FF>APPRAISE NOW</COL> (estimated)\n");}else{if slow{let _=write!(text,"SLOW {} FPS: ~{}s (estimated)\n",prefs.slowdown_fps,seconds(eta).str());}else{let _=write!(text,"Next: ~{}s (normal FPS)\n",seconds(eta).str());}}}
 else if !prefs.active_for(&snap.items[..snap.len]){let _=write!(text,"No enabled targets for these tiers\n");}else if s.scan.finished{let _=write!(text,"No match before timeout\n");}else{let _=write!(text,"Searching: {} RNG starts\n",s.scan.scanned);}
 if s.expanded{
  let batch=s.pinned.and_then(|t|rng::appraise(t.state,&snap.items[..snap.len])).unwrap_or(Batch::empty());s.page=s.page.min(batch.len.saturating_sub(1)/4);
  for i in s.page*4..(s.page*4+4).min(batch.len){let c=batch.charms[i];let _=write!(text,"<COL {}>{}#{} {}\n{}\n</COL>",if i==s.matched{"FFFF50FF"}else{"FFFFFFFF"},if i==s.matched{"TARGET "}else{""},i+1,charm_line(c,0).str(),charm_line(c,1).str());}
 }else{
  s.page=s.page.min(g.count.saturating_sub(1)/2);
  for i in s.page*2..(s.page*2+2).min(g.count){let group=&g.rows[i];let row=s.scan.rows[group.indices[0]as usize];let selected=group.indices[..group.count].iter().any(|&id|s.pinned.is_some_and(|t|t.state==s.scan.rows[id as usize].state));
   let _=write!(text,"<COL {}>{} {}/{} - ~{}s\n{}\n{}\n{} matching starts; item #{}\n</COL>",if selected{"FFFF50FF"}else{"FFFFFFFF"},if selected{"SELECTED"}else{"Choice"},i+1,g.count,seconds(row.distance.max(0)as f32/s.rate).str(),charm_line(row.charm,0).str(),charm_line(row.charm,1).str(),group.count,row.index+1);
  }
 }
 // Stable native line positions keep the mouse targets independent of result count.
 let lines=text.str().bytes().filter(|&c|c==b'\n').count();for _ in lines..11{let _=write!(text,"\n");}
 let _=write!(text,"{}\nInput lead: {}ms (change in settings)\n<ICON ANALOG_LS> {}\n<ICON ANALOG_RS>: close / Appraise stays active",if s.expanded{"<ICON PAD_L> / <ICON PAD_R>: batch page"}else{"<ICON PAD_L> / <ICON PAD_R>: choose desired"},s.input_lead_ms as u32,if s.expanded{"Show upcoming charms"}else{"Full selected batch"});
 let mut visible=PanelText::new();let _=write!(visible,"<COL FFFFFFFF>{}</COL>",text.str());crate::charm_panel::show(owner,true,visible.str());
 if slow{crate::charm_slow::pace(&mut s.pace_last,prefs.slowdown_fps);}
}

// Called immediately around the native batch transaction, on the game thread.
pub fn selected(owner:u32)->Option<(Rng,rng::Charm)>{let s=unsafe{&*STATE.0.get()};if !crate::input::open()||s.owner!=owner{return None;}let t=s.pinned?;let b=rng::appraise(t.state,&s.items[..s.len])?;Some((t.state,*b.charms.get(s.matched)?))}
pub fn complete(actual:Rng,target:Rng,desired:rng::Charm,results:Option<&[rng::Charm]>){let s=unsafe{&mut*STATE.0.get()};s.outcome=Some(results.map(|r|feedback::assess(actual,target,desired,r)).unwrap_or(Outcome::Unknown));s.result_seconds=15.0;s.slow.active=false;s.pace_last=0;}
pub fn result_active()->bool{unsafe{(*STATE.0.get()).result_seconds>0.0}}
pub fn draw_result(dt:f32,click:Option<(f32,f32)>){
 let s=unsafe{&mut*STATE.0.get()};s.result_seconds=(s.result_seconds-dt).max(0.0);
 let mut t=Text::new();match s.outcome.unwrap_or(Outcome::Unknown){
 Outcome::Success(i)=>{let _=write!(t,"Desired charm obtained — item #{}",i+1);},
 Outcome::Early(n)|Outcome::Late(n)=>{let direction=if matches!(s.outcome,Some(Outcome::Early(_))){"too soon"}else{"too late"};if let Some((frames,ms))=feedback::timing_estimate(n,s.rate,s.frame_seconds){let _=write!(t,"Missed by ~{} frames, ~{}ms {} (estimated; {} RNG advances)",frames,ms,direction,n);}else{let _=write!(t,"Appraised {} — {} RNG advances from target",direction,n);}},
 Outcome::Mismatch=>{let _=write!(t,"Result differed at the selected RNG state — prediction mismatch");},
 Outcome::Unknown=>{let _=write!(t,"Could not verify this appraisal — timing unknown");}}
 let io=imgui::get_io();let scale=(io.DisplaySize.y/1080.0).min(io.DisplaySize.x/1600.0).clamp(0.20,2.5);let x=18.0*scale;let y=io.DisplaySize.y*0.48;let d=imgui::DrawList::foreground();
 d.add_rect_filled(ImVec2{x,y},ImVec2{x:x+740.0*scale,y:y+100.0*scale},0xf5191713,2.0);
 crate::game_ui::text(&d,crate::game_ui::font(),18.0*scale,ImVec2{x:x+12.0*scale,y:y+18.0*scale},0xff46d8f2,t.str());
 crate::game_ui::text(&d,crate::game_ui::font(),15.0*scale,ImVec2{x:x+12.0*scale,y:y+58.0*scale},0xffe7e4df,"Compared with actual appraised charms. Controller remains with the game.");
 crate::game_ui::text(&d,crate::game_ui::font(),22.0*scale,ImVec2{x:x+705.0*scale,y:y+8.0*scale},0xffe7e4df,"X");
 if click.is_some_and(|(mx,my)|mx>=x+700.0*scale&&mx<x+740.0*scale&&my>=y&&my<y+40.0*scale)||!crate::input::open()||s.result_seconds==0.0{s.result_seconds=0.0;s.owner=0;crate::input::close();}
}
