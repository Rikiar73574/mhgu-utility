//! Passive appraisal overlay; all forecasts are computed from copied RNG state.
use core::{cell::UnsafeCell,fmt::Write};
use crate::{charm_native as native,charm_rng::{self as rng,Rng,Batch,Target,Status},Text};
use forge::{imgui,sys::imgui::ImVec2};
const ROWS:usize=15;
#[derive(Clone,Copy)]struct Forecast{state:Rng,distance:i32,first:rng::Charm}
impl Forecast{const fn empty()->Self{Self{state:Rng([0;4]),distance:0,first:rng::Charm{item:0,trees:[0;2],points:[0;2],slots:0,kind:0}}}}
struct State{owner:u32,items:[u16;rng::MAX_CHARMS],len:usize,last:Rng,rate:f32,elapsed:f32,advances:u32,rows:[Forecast;ROWS],count:usize,pinned:Option<Target>,page:usize,input_lead_ms:f32}
impl State{const fn new()->Self{Self{owner:0,items:[0;rng::MAX_CHARMS],len:0,last:Rng([0;4]),rate:60.0,elapsed:0.0,advances:0,rows:[Forecast::empty();ROWS],count:0,pinned:None,page:0,input_lead_ms:150.0}}}
struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}
static STATE:Local=Local(UnsafeCell::new(State::new()));
fn distance(a:Rng,b:Rng)->Option<u32>{let mut r=a;for i in 0..8192{if r==b{return Some(i);}r.step();}None}
fn advance(mut r:Rng,n:u32)->Rng{for _ in 0..n{r.step();}r}
fn seconds(value:f32)->Text{let mut t=Text::new();let tenths=(value.max(0.0)*10.0)as u32;let _=write!(t,"{}.{}",tenths/10,tenths%10);t}
pub fn reset(){unsafe{(*STATE.0.get()).owner=0;(*STATE.0.get()).pinned=None;}}
fn update(s:&mut State,snap:&native::Snapshot,dt:f32){
 let changed=s.owner!=snap.owner||s.len!=snap.len||s.items[..snap.len]!=snap.items[..snap.len];
 if changed{*s=State::new();s.owner=snap.owner;s.items=snap.items;s.len=snap.len;s.last=snap.rng;}
 if let Some(n)=distance(s.last,snap.rng){s.advances=s.advances.saturating_add(n);for r in &mut s.rows[..s.count]{r.distance=r.distance.saturating_sub(n as i32);}}else{s.count=0;if let Some(t)=&mut s.pinned{t.status=Status::Lost;}}
 if let Some(t)=&mut s.pinned{t.update(snap.rng);}s.last=snap.rng;
 s.elapsed+=dt;if s.elapsed>=0.5{if s.advances>0{s.rate=(s.advances as f32/s.elapsed).clamp(1.0,1000.0);}s.advances=0;s.elapsed=0.0;}
 while s.count>0&&s.rows[0].distance<=1{for i in 1..s.count{s.rows[i-1]=s.rows[i];}s.count-=1;}
 let mut keep=0;for i in 0..s.count{if rng::reachable(s.rows[i].distance.max(0)as u32,s.rate,snap.seconds){s.rows[keep]=s.rows[i];keep+=1;}}s.count=keep;
 let spacing=(s.rate*2.0)as u32;
 while s.count<ROWS{let d=if s.count==0{spacing.max(60)}else{s.rows[s.count-1].distance.max(0)as u32+spacing.max(60)};
  if !rng::reachable(d,s.rate,snap.seconds){break;}
  let state=advance(snap.rng,d);let Some(batch)=rng::appraise(state,&snap.items[..snap.len])else{break;};s.rows[s.count]=Forecast{state,distance:d as i32,first:batch.charms[0]};s.count+=1;
 }
}
fn charm_line(c:rng::Charm,part:usize)->Text{let mut t=Text::new();if part==0{let _=write!(t,"{} {:+}",crate::set_data::TREE_NAMES.get(c.trees[0]as usize).unwrap_or(&"Unknown"),c.points[0]);}else{if c.trees[1]!=0{let _=write!(t,"{} {:+}  ",crate::set_data::TREE_NAMES.get(c.trees[1]as usize).unwrap_or(&"Unknown"),c.points[1]);}let _=write!(t,"{} slots",c.slots);}t}
#[inline(never)]
pub fn draw(dt:f32,click:Option<(f32,f32)>){
 let s=unsafe{&mut*STATE.0.get()};let Some(snap)=native::snapshot()else{warning();return;};update(s,&snap,dt);
 let io=imgui::get_io();let scale=(io.DisplaySize.y/1080.0).min(io.DisplaySize.x/1600.0).clamp(0.20,2.5);let x=18.0*scale;let y=30.0*scale;let w=740.0;let h=970.0;
 let d=imgui::DrawList::foreground();let font=crate::game_ui::font();let v=|a:f32,b:f32|ImVec2{x:x+a*scale,y:y+b*scale};let text=|a:f32,b:f32,size:f32,color:u32,t:&str|crate::game_ui::text(&d,font,size*scale,v(a,b),color,t);
 d.add_rect_filled(v(0.0,0.0),v(w,h),0xf5191713,3.0);crate::game_ui::frame(&d,1,[x,y,w*scale,h*scale],0xffb5b0a5,scale);
 const GOLD:u32=0xff46d8f2;const WHITE:u32=0xffe7e4df;const MUTED:u32=0xffb5b0a5;const GREEN:u32=0xff80dc80;const RED:u32=0xff8080ee;
 text(16.0,13.0,26.0,GOLD,"Charm Sniper");let mut t=Text::new();let _=write!(t,"Appraisal closes in {}s",seconds(snap.seconds).str());text(330.0,17.0,20.0,if snap.seconds<10.0{RED}else{WHITE},t.str());
 text(16.0,48.0,15.0,MUTED,"Controller stays with the game. Use mouse to select; native Appraise confirms.");
 let hit=|a:f32,b:f32,ww:f32,hh:f32|click.is_some_and(|(mx,my)|{let p=v(a,b);mx>=p.x&&mx<p.x+ww*scale&&my>=p.y&&my<p.y+hh*scale});
 let closex=v(w-35.0,9.0);text(w-35.0,9.0,22.0,MUTED,"×");if click.is_some_and(|(mx,my)|mx>=closex.x&&mx<closex.x+28.0*scale&&my>=closex.y&&my<closex.y+28.0*scale){crate::input::close();return;}
 let mut now=snap.rng;now.step();let current=rng::appraise(now,&snap.items[..snap.len]).unwrap_or(Batch::empty());
 let pinned_batch=s.pinned.and_then(|t|rng::appraise(t.state,&snap.items[..snap.len])).unwrap_or(Batch::empty());
 text(16.0,79.0,19.0,GOLD,"If Appraise is pressed next frame");text(385.0,79.0,19.0,GOLD,"Pinned batch");
 let page_count=(snap.len+7)/8;s.page=s.page.min(page_count.saturating_sub(1));let from=s.page*8;
 for (col,batch) in [(16.0,&current),(385.0,&pinned_batch)]{for i in from..(from+8).min(batch.len){let yy=108.0+(i-from)as f32*36.0;let c=batch.charms[i];let a=charm_line(c,0);let b=charm_line(c,1);text(col,yy,17.0,WHITE,a.str());text(col,yy+18.0,14.0,MUTED,b.str());}}
 if s.pinned.is_none(){text(385.0,120.0,16.0,MUTED,"Select an upcoming batch below.");}
 if page_count>1{let mut t=Text::new();let _=write!(t,"Charms {}–{} / {}    ← previous    next →",from+1,(from+8).min(snap.len),snap.len);text(16.0,404.0,15.0,MUTED,t.str());if hit(220.0,397.0,110.0,28.0){s.page=s.page.saturating_sub(1);}if hit(350.0,397.0,110.0,28.0){s.page=(s.page+1).min(page_count-1);}}
 let mut phase=Text::new();let mut phasecolor=WHITE;
 if let Some(target)=s.pinned{
  match target.status{Status::Lost=>{let _=write!(phase,"Tracking lost — select a new batch");phasecolor=RED;},Status::Missed=>{let _=write!(phase,"Missed — select another batch");phasecolor=RED;},Status::Now|Status::Upcoming(_)=>{let eta=target.remaining.saturating_sub(1)as f32/s.rate;if !rng::reachable(target.remaining,s.rate,snap.seconds){let _=write!(phase,"Target too close to the appraisal deadline");phasecolor=RED;}else if eta<=s.input_lead_ms/1000.0{let _=write!(phase,"APPRAISE NOW — estimated input cue");phasecolor=GREEN;}else if eta<2.0{let _=write!(phase,"GET READY — about {}s",seconds(eta).str());phasecolor=GOLD;}else{let _=write!(phase,"Target in about {}s   ({} RNG advances)",seconds(eta).str(),target.remaining);}}}
 }else{let _=write!(phase,"Next {} batches before the deadline",s.count);}
 text(16.0,440.0,22.0,phasecolor,phase.str());text(16.0,470.0,14.0,MUTED,"Manual timing is not guaranteed; forecasts follow live RNG, not a fixed timer.");
 for i in 0..s.count{let row=s.rows[i];let yy=503.0+i as f32*24.0;let selected=s.pinned.is_some_and(|t|t.state==row.state);if selected{d.add_rect_filled(v(10.0,yy-2.0),v(w-10.0,yy+22.0),0xff314938,0.0);}
  let c=row.first;let summary=charm_line(c,0);let mut t=Text::new();let _=write!(t,"{:02}   ~{}s   {}   {} slots   +{} charms",i+1,seconds(row.distance.max(0)as f32/s.rate).str(),summary.str(),c.slots,snap.len.saturating_sub(1));text(16.0,yy,17.0,if selected{GOLD}else{WHITE},t.str());
  if hit(10.0,yy-2.0,w-20.0,24.0){s.pinned=Some(Target::new(snap.rng,row.state,row.distance.max(0)as u32));}
 }
 if s.count==0{text(16.0,515.0,18.0,MUTED,"No further safe target windows before timeout. Appraise normally.");}
 let mut lead=Text::new();let _=write!(lead,"Input lead: {}ms   −   +",s.input_lead_ms as u32);text(16.0,902.0,17.0,WHITE,lead.str());if hit(175.0,896.0,30.0,30.0){s.input_lead_ms=(s.input_lead_ms-25.0).max(0.0);}if hit(210.0,896.0,30.0,30.0){s.input_lead_ms=(s.input_lead_ms+25.0).min(500.0);}
 text(16.0,935.0,14.0,MUTED,"Rows refresh as they pass. Your pinned batch never changes automatically.");
}
fn warning(){let io=imgui::get_io();let d=imgui::DrawList::foreground();d.add_rect_filled(ImVec2{x:15.0,y:35.0},ImVec2{x:650.0_f32.min(io.DisplaySize.x-15.0),y:120.0},0xf5191713,2.0);crate::game_ui::text(&d,crate::game_ui::font(),20.0,ImVec2{x:28.0,y:48.0},0xff80c8ff,"Charm prediction unavailable for this appraisal list.");crate::game_ui::text(&d,crate::game_ui::font(),17.0,ImVec2{x:28.0,y:80.0},0xffeeeeee,"Controller remains available. Appraise normally before timeout.");}
