//! Guarded, read-only MHGU 1.4 quest-appraisal snapshot.
use crate::charm_rng::{Rng,MAX_CHARMS};
use core::ptr;
pub struct Snapshot{pub owner:u32,pub seconds:f32,pub rng:Rng,pub items:[u16;MAX_CHARMS],pub len:usize}
fn addr(pc:u32)->u32{forge::mem::text_addr()+pc-0x200000}
fn pointer(p:u32)->bool{p>=0x08000000&&p<0xa7fb0000&&p&3==0}
fn raw(p:u32)->u32{unsafe{ptr::read_volatile(p as*const u32)}}
fn global(pc:u32)->Option<u32>{let p=raw(addr(pc));pointer(p).then_some(p)}
static mut GUARD_REPORTED:bool=false;
fn incompatible_appraisal(){unsafe{
 // A recognized live waiting scene gives useful evidence of another patched
 // instruction; do not silently treat that as a supported snapshot layout.
 if GUARD_REPORTED{return;}let Some(mgr)=global(0x1a99458)else{return;};let obj=raw(mgr+0x174);
 if pointer(obj)&&raw(obj)==addr(0x195332c)&&raw(obj+0x3c)==6&&raw(obj+0x44)==2{
  GUARD_REPORTED=true;forge::log::prelude::warn!("Charm Sniper unavailable: appraisal instruction guard differs (possible UI mod conflict); native Appraise remains active");
 }
}}
fn object()->Option<u32>{
 // Check unchanged countdown and transaction instructions before any dynamic reads.
 if raw(addr(0x58485c))!=0xed942a55||raw(addr(0x585268))!=0xe1a00004{incompatible_appraisal();return None;}
 let mgr=global(0x1a99458)?;let obj=raw(mgr+0x174);
 if !pointer(obj)||raw(obj)!=addr(0x195332c){return None;}
 // State 6 is unappraised charms; substate 2 is waiting for Appraise input.
 // +0x4c is the previous reward category, not appraisal state. Harvest
 // quests can leave it at 0 instead of 3 before this same waiting scene.
 if raw(obj+0x3c)!=6||raw(obj+0x44)!=2||raw(obj+0x84)!=0{return None;}
 Some(obj)
}
pub fn owner()->Option<u32>{object()}
pub fn is_appraisal()->bool{object().is_some()}
pub fn snapshot()->Option<Snapshot>{
 let obj=object()?;let seconds=f32::from_bits(raw(obj+0x154));if !seconds.is_finite()||seconds<=0.0||seconds>180.0{return None;}
 let owner=global(0x1a8b458)?;let list=raw(owner+0xb08);let len=unsafe{ptr::read_volatile((owner+0xb16)as*const u8)}as usize;
 if len==0||len>MAX_CHARMS||!pointer(list)||list+len as u32*2>=0xa7fb0000{return None;}
 let mut items=[0;MAX_CHARMS];for i in 0..len{let item=unsafe{ptr::read_volatile((list+i as u32*2)as*const u16)};if !(353..=358).contains(&item){return None;}items[i]=item;}
 let gc=global(0x1a8ca48)?;let rng=Rng([raw(gc+0x20),raw(gc+0x24),raw(gc+0x28),raw(gc+0x2c)]);if rng.0==[0;4]{return None;}
 Some(Snapshot{owner:obj,seconds,rng,items,len})
}

// Observe the accepted native Appraise call and the generated equipment records.
// The original routine exclusively owns RNG and reward writes.
#[repr(C)]struct Hook([u32;19]);
static mut APPRAISE_HOOK:Hook=Hook([0;19]);static mut ORIGINAL:u32=0;
unsafe extern "C"{#[link_name="forge_hook_create"]fn hook(out:*mut Hook,target:u32,detour:u32,original:*mut u32)->*mut Hook;}
pub fn install(){unsafe{
 let pc=addr(0x58a6a4);let stock=raw(pc)==0xe92d47f0&&raw(pc+4)==0xe1a04000;let chained=raw(pc)==0xe51ff004&&raw(pc+4)!=0&&raw(pc+4)&3==0;if !stock&&!chained{return;}
 if hook(&raw mut APPRAISE_HOOK,pc,appraise as*const()as u32,&raw mut ORIGINAL).is_null(){ORIGINAL=0;}
}}
unsafe extern "C" fn appraise(obj:u32){unsafe{
 let selected=crate::charm_sniper::selected(obj);let before=snapshot().filter(|s|s.owner==obj);
 let original:unsafe extern "C" fn(u32)=core::mem::transmute(ORIGINAL);crate::charm_panel::close();original(obj);
 if let (Some((target,desired)),Some(snap))=(selected,before){
  let actual=snap.rng;
  let count=raw(obj+0x84)as usize;let list=raw(obj+0x7c);let mut results=[crate::charm_rng::Charm::default();MAX_CHARMS];
  let valid=count==snap.len&&count>0&&count<=MAX_CHARMS&&pointer(list)&&list.checked_add(count as u32*52).is_some_and(|end|end<0xa7fb0000);
  if valid{for (i,c)in results[..count].iter_mut().enumerate(){if snap.items[i]>356{continue;}let p=list+i as u32*52;c.trees=[ptr::read_volatile((p+0x18)as*const u8),ptr::read_volatile((p+0x19)as*const u8)];c.points=[ptr::read_volatile((p+0x1a)as*const i8),ptr::read_volatile((p+0x1b)as*const i8)];c.slots=ptr::read_volatile((p+0x1c)as*const u8);}}
  crate::charm_sniper::complete(actual,target,desired,if valid{Some(&results[..count])}else{None});
 }
}}
