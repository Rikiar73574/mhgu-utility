#![allow(dead_code,non_snake_case,unused_imports)]
extern crate self as forge;
use core::{cell::UnsafeCell,fmt::{self,Write}};
use std::{io::{BufRead,Write as IoWrite},sync::mpsc,time::{Instant,Duration}};
pub struct Entry{pub name:&'static str,pub kind:u8,pub body:&'static str,pub links:&'static[(usize,&'static str)]}
// SHARED_MODULES
fn preview_time()->f64{static START:std::sync::OnceLock<Instant>=std::sync::OnceLock::new();START.get_or_init(Instant::now).elapsed().as_secs_f64()}
fn enter(_: &mut Ui,_:usize){}
fn enter_weapon(_: &mut Ui,_:usize){}
mod input{pub fn close(){}}
// The host preview has no mounted game language files.
mod language{
 pub fn translated<R>(text:&str,draw:impl FnOnce(&str)->R)->R{draw(text)}
}
mod storage{
 pub struct Location{pub path:&'static core::ffi::CStr,pub display:&'static str,pub defaults:&'static str}
 impl Location{
  pub fn read<'a>(&self,b:&'a mut[u8])->Result<&'a str,()>{let p=std::env::var("PREVIEW_PROFILE").map_err(|_|())?;let text=std::fs::read(std::path::Path::new(&p).join("utility_set_builder.txt")).unwrap_or(self.defaults.as_bytes().to_vec());if text.len()>b.len(){return Err(());}b[..text.len()].copy_from_slice(&text);core::str::from_utf8(&b[..text.len()]).map_err(|_|())}
  pub fn save(&self,text:&str)->Result<(),()>{let p=std::env::var("PREVIEW_PROFILE").map_err(|_|())?;let p=std::path::Path::new(&p).join("utility_set_builder.txt");let tmp=p.with_extension("tmp");std::fs::write(&tmp,text).and_then(|_|std::fs::rename(tmp,p)).map_err(|_|())}
 }
}
mod wishlist{
 pub const ARMOR_BASE:usize=1_000_000;
 thread_local!{static ROWS:std::cell::RefCell<std::collections::BTreeSet<(usize,usize)>>=Default::default();}
 pub fn contains(a:usize,b:usize)->bool{ROWS.with(|r|r.borrow().contains(&(a,b)))}
 pub fn toggle(a:usize,b:usize){ROWS.with(|r|{let mut r=r.borrow_mut();if !r.remove(&(a,b)){r.insert((a,b));}});}
 pub fn failed()->bool{false}
}
pub mod sys{pub mod imgui{#[derive(Clone,Copy,Default)]pub struct ImVec2{pub x:f32,pub y:f32}pub struct ImFont;#[derive(Clone,Copy)]pub enum ImDrawFlags{None}}}
thread_local!{static OPS:std::cell::RefCell<Vec<String>>=Default::default();static TEXTS:std::cell::RefCell<Vec<String>>=Default::default();}
fn quote(s:&str)->String{let mut out=String::from("\"");for c in s.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if c<' '=>{write!(out,"\\u{:04x}",c as u32).unwrap();},c=>out.push(c)}}out.push('"');out}
fn op(kind:&str,a:[f32;4],c:u32){OPS.with(|o|o.borrow_mut().push(format!("[{},[{}, {}, {}, {}],{}]",quote(kind),a[0],a[1],a[2],a[3],c)));}
fn record_text(x:f32,y:f32,size:f32,c:u32,t:&str){TEXTS.with(|v|v.borrow_mut().push(quote(t)));OPS.with(|o|o.borrow_mut().push(format!("[\"text\",[{x},{y},{size}],[{c},{}]]",quote(t))));}
fn record_heading(x:f32,y:f32,size:f32,c:u32,t:&str){TEXTS.with(|v|v.borrow_mut().push(quote(t)));OPS.with(|o|o.borrow_mut().push(format!("[\"text\",[{x},{y},{size}],[{c},{},\"native\"]]",quote(t))));}

pub mod imgui{
 use crate::sys::imgui::ImVec2;
 #[derive(Clone,Copy)]pub struct DrawList;
 pub struct Io{pub MousePos:ImVec2,pub MouseDelta:ImVec2,pub MouseClicked:[bool;5]}
 static mut IO:Io=Io{MousePos:ImVec2{x:-1.0,y:-1.0},MouseDelta:ImVec2{x:0.0,y:0.0},MouseClicked:[false;5]};
 pub fn get_io()->&'static Io{unsafe{&*(&raw const IO)}}
 pub fn mouse(p:Option<(f32,f32)>){unsafe{IO.MousePos=p.map(|(x,y)|ImVec2{x,y}).unwrap_or(ImVec2{x:-1.0,y:-1.0});IO.MouseDelta=ImVec2{x:if p.is_some(){1.0}else{0.0},y:0.0};}}
 pub fn get_time()->f64{crate::preview_time()}
 impl DrawList{
  pub fn foreground()->Self{Self}
  pub fn add_rect_filled(&self,a:ImVec2,b:ImVec2,c:u32,_:f32){crate::op("ImDrawList_AddRectFilled",[a.x,a.y,b.x,b.y],c);}
  pub fn add_rect_filled_multicolor(&self,a:ImVec2,b:ImVec2,c:u32,d:u32,e:u32,f:u32){crate::OPS.with(|o|o.borrow_mut().push(format!("[\"gradient\",[{},{},{},{}],[{c},{d},{e},{f}]]",a.x,a.y,b.x,b.y)));}
  pub fn add_rect(&self,a:ImVec2,b:ImVec2,c:u32,_:f32,t:f32,_:crate::sys::imgui::ImDrawFlags){
   let top_right=ImVec2{x:b.x,y:a.y};let bottom_left=ImVec2{x:a.x,y:b.y};
   for (start,end) in [(a,top_right),(top_right,b),(b,bottom_left),(bottom_left,a)]{self.add_line(start,end,c,t);}
  }
  pub fn add_circle_filled(&self,p:ImVec2,r:f32,c:u32,_:i32){crate::op("circle",[p.x,p.y,r,0.0],c);}
  pub fn add_line(&self,a:ImVec2,b:ImVec2,c:u32,_:f32){crate::op("ImDrawList_AddLine",[a.x,a.y,b.x,b.y],c);}
  pub fn push_clip_rect(&self,a:ImVec2,b:ImVec2,_:bool){crate::op("ImDrawList_PushClipRect",[a.x,a.y,b.x,b.y],0);}
  pub fn pop_clip_rect(&self){crate::op("ImDrawList_PopClipRect",[0.0;4],0);}
 }
}
mod desktop{
 use crate::Ui;
 #[derive(Clone,Copy)]pub enum Action{None,Back,Search,SearchKey(usize),Workbench(u8,usize),BuilderSelect(usize),BuilderEffect(usize),BuilderFocus(usize),BuilderWeapon,BuilderResult(usize),Armor(usize)}
 pub fn apply(u:&mut Ui,a:Action){match a{Action::None=>{},Action::Back=>crate::set_builder::back(u),Action::Search=>{u.pc_search=true;u.editor.end(u.len,false);},Action::Workbench(c,i)=>crate::set_workbench::command(u,c,i),Action::BuilderSelect(i)=>crate::set_builder::toggle(i),Action::BuilderEffect(i)=>crate::set_builder::show_effect(i),Action::BuilderFocus(i)=>crate::set_builder::focus_skill(i),Action::BuilderWeapon=>crate::set_builder::open_weapon(u),Action::BuilderResult(i)=>crate::set_builder::select_result(i),Action::SearchKey(i)=>{u.typing=!crate::search::edit(&mut u.query,&mut u.len,crate::search::KEYS[i]);u.dirty=true;},Action::Armor(_)=>{}}}
 pub fn prompt(s:&str)->crate::Text{use core::fmt::Write;let mut out=crate::Text::new();let _=write!(out,"{}",s.replace("B:","Enter:").replace("A:","Esc:").replace("Y:","F9:"));out}
}
fn rebuild(u:&mut Ui){if !u.dirty{return;}u.count=0;let q=core::str::from_utf8(&u.query[..u.len]).unwrap_or("").to_lowercase();for(i,a)in set_data::ACTIVATIONS.iter().enumerate(){if a.points>0&&set_workbench::skill_matches(a.tree)&&a.name.to_lowercase().contains(&q){u.results[u.count]=i as u16;u.count+=1;}}u.results[..u.count].sort_unstable_by_key(|&i|set_data::ACTIVATIONS[i as usize].name);u.selected=u.selected.min(u.count.saturating_sub(1));u.dirty=false;}
fn bits(u:&mut Ui,p:u32){if p&2!=0{set_builder::back(u);return;}if !set_workbench::input(u,p){set_builder::input(u,p);}u.dirty=true;}
fn key(u:&mut Ui,k:u32){u.desktop=true;if k==41{set_builder::back(u);return;}if k==43{bits(u,1<<7);return;}if u.pc_search&&k==40{u.pc_search=false;return;}
 if (4..=39).contains(&k)||k==44||k==45||k==52||k==42{if !set_workbench::allows_text(){return;}if !u.pc_search{u.editor.end(u.len,false);}u.pc_search=true;if k==42{u.editor.delete(&mut u.query,&mut u.len,true);}else{let c=match k{4..=29=>(b'a'+(k-4)as u8)as char,30..=38=>(b'1'+(k-30)as u8)as char,39=>'0',44=>' ',45=>'-',_=>'\''};u.editor.insert(&mut u.query,&mut u.len,&c.to_string());}u.dirty=true;return;}
 if u.pc_search&&matches!(k,79|80){u.editor.step(&u.query[..u.len],k==79,false);return;}if matches!(k,81|82){u.pc_search=false;}
 let p=match k{40=>1,79=>1<<14,80=>1<<12,81=>1<<15,82=>1<<13,65=>1<<5,66=>1<<2,67=>1<<4,47=>1<<8,48=>1<<9,_=>0};if p!=0{bits(u,p);}
}
fn render(u:&mut Ui,point:Option<(f32,f32)>){rebuild(u);OPS.with(|o|o.borrow_mut().clear());TEXTS.with(|o|o.borrow_mut().clear());view::render(u,point);}
fn emit(frame:u64){let ops=OPS.with(|o|o.borrow().join(","));let text=TEXTS.with(|o|o.borrow().join(","));let s=set_builder::state();println!("{{\"ops\":[{ops}],\"text\":[{text}],\"frame\":{frame},\"diagnostics\":{{\"armor\":{:?},\"jewels\":{},\"visited\":{},\"elapsed\":{},\"backend\":\"native-rust\"}}}}",s.armor_count,s.jewel_count,s.visited,s.search.elapsed);std::io::stdout().flush().unwrap();}
fn main(){
 set_player::init();let u=unsafe{&mut*UI.0.get()};u.desktop=true;set_workbench::enter(0);set_builder::open(u);rebuild(u);
 let(tx,rx)=mpsc::channel();std::thread::spawn(move||{for line in std::io::stdin().lock().lines(){match line{Ok(l)=>{if tx.send(l).is_err(){break;}},Err(_)=>break,}}let _=tx.send(String::from("quit"));});
 let mut frame=0u64;let mut next=Instant::now();let mut alive=Instant::now();let mut was_active=false;
 loop{
  let begin=Instant::now();let mut redraw=false;let mut point=None;
  while let Ok(line)=rx.try_recv(){let p:Vec<&str>=line.split_whitespace().collect();match p.first().copied(){Some("quit")=>return,Some("bits")=>{u.desktop=false;bits(u,p[1].parse().unwrap());},Some("key")=>key(u,p[1].parse().unwrap()),Some("click")=>{u.desktop=true;point=Some((p[1].parse().unwrap(),p[2].parse().unwrap()));},Some("hover")=>{u.desktop=true;imgui::mouse(Some((p[1].parse().unwrap(),p[2].parse().unwrap())));},Some("wheel")=>set_builder::page(u,p[1]=="-1"),_=>{}}redraw=true;}
  let active=matches!(set_builder::state().phase,set_builder::Phase::Searching|set_builder::Phase::Preparing)&&set_builder::state().show_results;
  if active{set_builder::tick();}
  if frame==0||redraw||(was_active&&!active)||(active&&Instant::now()>=next){render(u,point);if point.is_some(){render(u,None);}imgui::mouse(None);emit(frame);frame+=1;next=Instant::now()+Duration::from_millis(100);alive=Instant::now();}
  if std::env::var_os("PREVIEW_PARENT_PID").is_some()&&alive.elapsed().as_secs()>3600{return;}
  was_active=active;
  if let Some(d)=(begin+Duration::from_secs_f64(1.0/60.0)).checked_duration_since(Instant::now()){std::thread::sleep(d);}
 }
}
