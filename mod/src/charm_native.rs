//! Guarded, read-only MHGU 1.4 quest-appraisal snapshot.
use crate::charm_rng::{Rng,MAX_CHARMS};
use core::ptr;
pub struct Snapshot{pub owner:u32,pub seconds:f32,pub rng:Rng,pub items:[u16;MAX_CHARMS],pub len:usize}
fn addr(pc:u32)->u32{forge::mem::text_addr()+pc-0x200000}
fn pointer(p:u32)->bool{p>=0x08000000&&p<0xa7fb0000&&p&3==0}
fn raw(p:u32)->u32{unsafe{ptr::read_volatile(p as*const u32)}}
fn global(pc:u32)->Option<u32>{let p=raw(addr(pc));pointer(p).then_some(p)}
fn object()->Option<u32>{
 // Check unchanged countdown and transaction instructions before any dynamic reads.
 if raw(addr(0x58485c))!=0xed942a55||raw(addr(0x585268))!=0xe1a00004{return None;}
 let mgr=global(0x1a99458)?;let obj=raw(mgr+0x174);
 if !pointer(obj)||raw(obj)!=addr(0x195332c){return None;}
 // State 6 is unappraised charms; substate 2 is waiting for Appraise input.
 if raw(obj+0x3c)!=6||raw(obj+0x4c)!=3||raw(obj+0x44)!=2||raw(obj+0x84)!=0{return None;}
 Some(obj)
}
pub fn is_appraisal()->bool{object().is_some()}
pub fn snapshot()->Option<Snapshot>{
 let obj=object()?;let seconds=f32::from_bits(raw(obj+0x154));if !seconds.is_finite()||seconds<=0.0||seconds>180.0{return None;}
 let owner=global(0x1a8b458)?;let list=raw(owner+0xb08);let len=unsafe{ptr::read_volatile((owner+0xb16)as*const u8)}as usize;
 if len==0||len>MAX_CHARMS||!pointer(list)||list+len as u32*2>=0xa7fb0000{return None;}
 let mut items=[0;MAX_CHARMS];for i in 0..len{let item=unsafe{ptr::read_volatile((list+i as u32*2)as*const u16)};if !(353..=356).contains(&item){return None;}items[i]=item;}
 let gc=global(0x1a8ca48)?;let rng=Rng([raw(gc+0x20),raw(gc+0x24),raw(gc+0x28),raw(gc+0x2c)]);if rng.0==[0;4]{return None;}
 Some(Snapshot{owner:obj,seconds,rng,items,len})
}
