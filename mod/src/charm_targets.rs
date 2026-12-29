//! Editable per-tier minimum targets, persisted independently of Set Builder.
use core::fmt::{self,Write};
use crate::charm_rng::{self,Charm};
pub const CAPACITY:usize=32;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]pub struct Rule{pub item:u16,pub trees:[u8;2],pub points:[i8;2],pub slots:u8,pub enabled:bool}
impl Rule{
 pub fn valid(self)->bool{(353..=356).contains(&self.item)&&self.trees[0]>0&&self.trees[0]<=205&&self.trees[1]<=205&&self.trees[0]!=self.trees[1]&&self.points[0]>0&&self.points[0]<=31&&((self.trees[1]==0&&self.points[1]==0)||(self.trees[1]>0&&self.points[1]>0&&self.points[1]<=31))&&self.slots<=3}
 pub fn attainable(self)->bool{self.valid()&&charm_rng::attainable(self.item,self.trees,self.points,self.slots)}
 pub fn matches(self,c:Charm)->bool{self.enabled&&self.item==c.item&&c.slots>=self.slots&&(0..2).all(|i|self.trees[i]==0||(0..2).any(|j|c.trees[j]==self.trees[i]&&c.points[j]>=self.points[i]))}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Preferences{pub rules:[Rule;CAPACITY],pub len:usize,pub input_lead_ms:u32,pub slowdown_enabled:bool,pub slowdown_fps:u32,pub slowdown_window_ms:u32}
impl Preferences{
 pub const fn empty()->Self{Self{rules:[Rule{item:0,trees:[0;2],points:[0;2],slots:0,enabled:false};CAPACITY],len:0,input_lead_ms:0,slowdown_enabled:true,slowdown_fps:10,slowdown_window_ms:3000}}
 pub fn defaults()->Self{let mut p=Self::empty();for (item,tree,points,slots)in [
 (353,18,4,1),(353,70,4,1),(353,90,6,1),
 (354,18,7,2),(354,70,7,2),(354,85,6,2),(354,42,6,2),(354,90,8,2),
 (355,18,10,3),(355,70,10,3),(355,71,5,3),(355,77,5,3),(355,85,6,3),(355,42,6,3),(355,90,10,3),
 (356,18,10,3),(356,70,10,3),(356,71,6,3),(356,77,6,3),(356,75,5,3),(356,72,5,3),(356,42,10,3),(356,85,7,3),(356,90,10,3)]{p.rules[p.len]=Rule{item,trees:[tree,0],points:[points,0],slots,enabled:true};p.len+=1;}for second in [70,85]{p.rules[p.len]=Rule{item:354,trees:[18,second],points:[4,2],slots:2,enabled:true};p.len+=1;}p}
 pub fn find(&self,c:Charm)->Option<usize>{self.rules[..self.len].iter().position(|r|r.matches(c))}
 pub fn active_for(&self,items:&[u16])->bool{self.rules[..self.len].iter().any(|r|r.enabled&&items.contains(&r.item))}
 pub fn reset_tier(&mut self,item:u16)->bool{let defaults=Self::defaults();let keep=self.rules[..self.len].iter().filter(|r|r.item!=item).count();let add=defaults.rules[..defaults.len].iter().filter(|r|r.item==item).count();if keep+add>CAPACITY{return false;}let mut n=0;for i in 0..self.len{if self.rules[i].item!=item{self.rules[n]=self.rules[i];n+=1;}}self.len=n;let defaults=Self::defaults();for r in &defaults.rules[..defaults.len]{if r.item==item&&self.len<CAPACITY{self.rules[self.len]=*r;self.len+=1;}}true}
 pub fn write(&self,out:&mut impl Write)->fmt::Result{writeln!(out,"utility-charm-targets=1")?;writeln!(out,"input-lead-ms={}",self.input_lead_ms)?;writeln!(out,"slowdown-enabled={}",self.slowdown_enabled as u8)?;writeln!(out,"slowdown-fps={}",self.slowdown_fps)?;writeln!(out,"slowdown-window-ms={}",self.slowdown_window_ms)?;for r in &self.rules[..self.len]{writeln!(out,"{},{},{},{},{},{},{}",r.item,r.trees[0],r.points[0],r.trees[1],r.points[1],r.slots,r.enabled as u8)?;}writeln!(out,"end")}
 pub fn parse(text:&str)->Result<Self,()>{let mut lines=text.lines();if lines.next()!=Some("utility-charm-targets=1"){return Err(());}let mut p=Self::empty();let mut end=false;let mut defaults=false;let mut lead=false;let mut slow=0u8;for line in lines{if end{if !line.trim().is_empty(){return Err(());}continue;}if line=="end"{end=true;continue;}if let Some(value)=line.strip_prefix("input-lead-ms="){if lead{return Err(());}p.input_lead_ms=value.parse().map_err(|_|())?;if p.input_lead_ms>500{return Err(());}lead=true;continue;}if let Some((key,value))=line.split_once('='){let bit=match key{"slowdown-enabled"=>1,"slowdown-fps"=>2,"slowdown-window-ms"=>4,_=>return Err(())};if slow&bit!=0{return Err(());}slow|=bit;let value:u32=value.parse().map_err(|_|())?;match bit{1=>{if value>1{return Err(());}p.slowdown_enabled=value!=0;},2=>{if !(5..=10).contains(&value){return Err(());}p.slowdown_fps=value;},_=>{if !(500..=10_000).contains(&value){return Err(());}p.slowdown_window_ms=value;}}continue;}if line=="defaults"&&p.len==0&&!defaults{let settings=(p.input_lead_ms,p.slowdown_enabled,p.slowdown_fps,p.slowdown_window_ms);p=Self::defaults();p.input_lead_ms=settings.0;p.slowdown_enabled=settings.1;p.slowdown_fps=settings.2;p.slowdown_window_ms=settings.3;defaults=true;continue;}if defaults||p.len==CAPACITY{return Err(());}let mut values=[0u16;7];let mut fields=line.split(',');for v in &mut values{*v=fields.next().ok_or(())?.parse().map_err(|_|())?;}if fields.next().is_some()||values[1]>205||values[3]>205||values[2]>31||values[4]>31||values[5]>3||values[6]>1{return Err(());}let r=Rule{item:values[0],trees:[values[1]as u8,values[3]as u8],points:[values[2]as i8,values[4]as i8],slots:values[5]as u8,enabled:values[6]!=0};if !r.attainable(){return Err(());}p.rules[p.len]=r;p.len+=1;}if !end{return Err(());}Ok(p)}
}
pub fn tier_name(item:u16)->&'static str{match item{353=>"Mystery",354=>"Shining / Luminous",355=>"Timeworn / Gleaming",_=>"Enduring / Ancient"}}
#[cfg(target_arch="arm")]mod live{
 use super::*;use core::cell::UnsafeCell;
 const FILE:crate::storage::Location=crate::storage::Location{path:c"savedata:/utility_charm_targets.ini",display:"Charm Sniper targets",defaults:"utility-charm-targets=1\ndefaults\nend\n"};
 struct State{value:Preferences,ready:bool,loaded:bool,revision:u32,error:bool,wait:f32}
 struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}
 static STATE:Local=Local(UnsafeCell::new(State{value:Preferences::empty(),ready:false,loaded:false,revision:0,error:false,wait:0.0}));
 pub fn preferences()->Preferences{unsafe{let s=&mut*STATE.0.get();if !s.ready{s.value=Preferences::defaults();s.ready=true;}s.value}}
 /// Call only in the town configuration view. The timed overlay never mounts saves.
 const BACKUP:crate::storage::Location=crate::storage::Location{path:c"savedata:/utility_charm_targets.backup.ini",display:"Charm Sniper target backup",defaults:"utility-charm-targets=1\ndefaults\nend\n"};
 pub fn load(){unsafe{let s=&mut*STATE.0.get();if s.loaded{return;}let mut bytes=[0;2048];let primary=FILE.read(&mut bytes).ok().and_then(|text|Preferences::parse(text).ok());let recovered=primary.is_none();let value=primary.or_else(||BACKUP.read(&mut bytes).ok().and_then(|text|Preferences::parse(text).ok()));if let Some(p)=value{s.value=p;s.ready=true;s.loaded=true;s.error=recovered;s.revision=s.revision.wrapping_add(1);}else{s.error=true;}}}
 struct Buffer{bytes:[u8;2048],len:usize}
 impl Buffer{fn new()->Self{Self{bytes:[0;2048],len:0}}fn text(&self)->&str{core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")}}
 impl Write for Buffer{fn write_str(&mut self,s:&str)->fmt::Result{if self.len+s.len()>self.bytes.len(){return Err(fmt::Error);}self.bytes[self.len..self.len+s.len()].copy_from_slice(s.as_bytes());self.len+=s.len();Ok(())}}
 pub fn save(value:Preferences)->bool{let mut next=Buffer::new();let mut old=Buffer::new();if value.write(&mut next).is_err()||preferences().write(&mut old).is_err(){return false;}let failed=BACKUP.save(old.text()).is_err()||FILE.save(next.text()).is_err();unsafe{let s=&mut*STATE.0.get();s.error=failed;if !failed{s.value=value;s.loaded=true;s.ready=true;s.revision=s.revision.wrapping_add(1);}!failed}}
 pub fn tick(dt:f32){unsafe{let s=&mut*STATE.0.get();if s.loaded{return;}s.wait+=dt.max(0.0);if s.wait<2.0{return;}s.wait=0.0;}
  let base=forge::mem::text_addr();let word=|a:u32|unsafe{core::ptr::read_volatile(a as*const u32)};let valid=|p:u32|p>=0x08000000&&p<0xa7fa0000&&p&3==0;let gc=word(base+0x188ca48);let save=word(base+0x1897f78);let mgr=word(base+0x1885b58);if !valid(gc)||!valid(save)||!valid(mgr)||unsafe{core::ptr::read_volatile((gc+0x4c)as*const u8)}>7{return;}let local=word(gc+0x30);if local>3{return;}let actor=word(mgr+0x1c+local*4);if valid(actor)&&valid(word(actor+0x13c4)){load();}
 }
 pub fn revision()->u32{unsafe{(*STATE.0.get()).revision}}
 pub fn failed()->bool{unsafe{(*STATE.0.get()).error}}
}
#[cfg(target_arch="arm")]pub use live::*;
