//! Borrow the appraisal menu's native frame and message objects. No new GUI objects.
use core::{cell::UnsafeCell,ptr,mem};
struct State{owner:u32,ui:u32,frame:u32,timer:[u32;2],message:u32,scale:u32,y:[u32;2],style:[u32;5],expanded:bool,text:[u8;768],len:usize,dirty:bool}
impl State{const fn new()->Self{Self{owner:0,ui:0,frame:0,timer:[0;2],message:0,scale:0,y:[0;2],style:[0;5],expanded:false,text:[0;768],len:0,dirty:false}}}
struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}static STATE:Local=Local(UnsafeCell::new(State::new()));
fn at(pc:u32)->u32{forge::mem::text_addr()+pc-0x200000}
fn valid(p:u32)->bool{(0x08000000..0xa7fb0000).contains(&p)&&p&3==0}
fn get(p:u32)->u32{unsafe{ptr::read_volatile(p as*const u32)}}
fn put(p:u32,v:u32){unsafe{ptr::write_volatile(p as*mut u32,v)}}
fn bank(ui:u32,index:u32)->Option<u32>{let h=get(ui+0x24);if !valid(h)||get(h+0x298)<=index{return None;}let a=get(h+0xf8);if !valid(a){return None;}let p=get(a+index*4);valid(p).then_some(p)}
fn message(ui:u32,index:u32)->Option<u32>{let p=bank(ui,index)?;let map=get(p+0xd8);if !valid(map){return None;}let m=get(map+4);(valid(m)&&get(m)==at(0x198fdc8)&&get(m+0x50)==2).then_some(m)}
fn label(ui:u32,index:u32,text:*const u8){unsafe{let f:unsafe extern "C" fn(u32,u32,u32,*const u8)=mem::transmute(at(0x76e808));f(ui,index,1,text);}}
fn dirty(p:u32){put(p+0x54,get(p+0x54)|0x10000);}
pub fn show(owner:u32,expanded:bool,text:&str)->bool{unsafe{
 let s=&mut*STATE.0.get();if s.owner!=owner{
  *s=State::new();let array=get(owner+0x34);if !valid(array){return false;}let ui=get(array);if !valid(ui)||get(ui)!=at(0x1975b7c){return false;}
  let Some(frame)=bank(ui,4)else{return false;};let Some(simple_timer)=bank(ui,26)else{return false;};let Some(storage_timer)=bank(ui,48)else{return false;};let timer=[simple_timer,storage_timer];let Some(m)=message(ui,7)else{return false;};if message(ui,6).is_none(){return false;}
  s.owner=owner;s.ui=ui;s.frame=frame;s.timer=timer;s.message=m;s.scale=get(frame+0xa4);s.y=[get(timer[0]+0x94),get(timer[1]+0x94)];for(i,off)in[0xc0,0xc4,0xcc,0xbc,0xc8].iter().enumerate(){s.style[i]=get(m+off);}s.dirty=true;
 }
 let bytes=text.as_bytes();let n=bytes.len().min(767);if s.len!=n||s.text[..n]!=bytes[..n]||s.expanded!=expanded{s.text[..n].copy_from_slice(&bytes[..n]);s.text[n]=0;s.len=n;s.dirty=true;}if s.expanded&&!expanded{ptr::write_volatile((owner+0x55)as*mut u8,1);}s.expanded=expanded;
 // Native label refresh or another UI mod may overwrite this between renders.
 // Keep the entry hint alive even while collapsed and without our refresh hook.
 label(s.ui,6,c"Appraise  Hold <ICON ANALOG_RS> / F8".as_ptr().cast());
 apply(s);true
}}
fn apply(s:&mut State){
 if !s.dirty{return;}s.dirty=false;
 label(s.ui,6,c"Appraise  Hold <ICON ANALOG_RS> / F8".as_ptr().cast());
 if s.expanded{
  // Native frame uses 20px edge units: 7.5 is the original 150px menu.
  put(s.frame+0xa4,18.0f32.to_bits());dirty(s.frame);
  // The native menu switches between a timer-only group (26) and a complete
  // timer/storage-capacity group (48). Move the parent, including all labels.
  for timer in s.timer{put(timer+0x94,430.0f32.to_bits());dirty(timer);}
  for(off,value)in[(0xc0,17),(0xc4,17),(0xcc,330.0f32.to_bits()),(0xbc,0xffffffff),(0xc8,310.0f32.to_bits())]{put(s.message+off,value);}
  put(s.message+0xf0,get(s.message+0xf0)|0x10000);
  label(s.ui,7,s.text.as_ptr());
  unsafe{let visible:unsafe extern "C" fn(u32,u32,u32,u32)=mem::transmute(at(0x76e530));visible(s.ui,7,1,1);visible(s.ui,8,1,0);}
 }else{restore(s);}
}
fn restore(s:&State){
 put(s.frame+0xa4,s.scale);dirty(s.frame);for(i,timer)in s.timer.iter().enumerate(){put(timer+0x94,s.y[i]);dirty(*timer);}
 for(i,off)in[0xc0,0xc4,0xcc,0xbc,0xc8].iter().enumerate(){put(s.message+off,s.style[i]);}put(s.message+0xf0,get(s.message+0xf0)|0x10000);
}
/// Restore before the Appraise transaction or while this same scene still owns the objects.
pub fn close(){unsafe{let s=&mut*STATE.0.get();if s.owner==0{return;}let mgr=get(at(0x1a99458));if valid(mgr)&&get(mgr+0x174)==s.owner&&get(s.owner)==at(0x195332c){restore(s);ptr::write_volatile((s.owner+0x55)as*mut u8,1);}*s=State::new();}}
#[repr(C)]struct Hook([u32;19]);static mut HOOK:Hook=Hook([0;19]);static mut ORIGINAL:u32=0;static mut COLOR_HOOK:Hook=Hook([0;19]);static mut COLOR_ORIGINAL:u32=0;
unsafe extern "C"{#[link_name="forge_hook_create"]fn hook(out:*mut Hook,target:u32,detour:u32,original:*mut u32)->*mut Hook;}
// Forge replaces the first two instructions with LDR pc + trampoline address.
// Chain through Forge instead of silently abandoning labels when another mod
// installed an earlier hook at this same verified native entry.
fn entry(p:u32,stock:u32)->bool{get(p)==stock||(get(p)==0xe51ff004&&get(p+4)!=0&&get(p+4)&3==0)}
pub fn install(){unsafe{let p=at(0x824bf8);if entry(p,0xe92d4070){hook(&raw mut HOOK,p,refresh as*const()as u32,&raw mut ORIGINAL);}let p=at(0x824d00);if entry(p,0xe92d41f0){hook(&raw mut COLOR_HOOK,p,colors as*const()as u32,&raw mut COLOR_ORIGINAL);}}}
// Native selection/disabled recolouring runs every game frame, after label refresh.
// Keep our borrowed text readable without enabling the native Send to Box action.
unsafe extern "C" fn colors(ui:u32,entries:u32,selected:u32){unsafe{let f:unsafe extern "C" fn(u32,u32,u32)=mem::transmute(COLOR_ORIGINAL);f(ui,entries,selected);let s=&*STATE.0.get();if ui==s.ui&&s.owner!=0&&s.expanded{put(s.message+0xbc,0xffffffff);put(s.message+0xf0,get(s.message+0xf0)|0x10000);}}}
unsafe extern "C" fn refresh(ui:u32,strings:u32,enabled:u32){unsafe{let f:unsafe extern "C" fn(u32,u32,u32)=mem::transmute(ORIGINAL);f(ui,strings,enabled);let s=&mut*STATE.0.get();if ui==s.ui&&s.owner!=0{s.dirty=true;apply(s);}}}

/// Native message transforms use the same centered 1280x720 HUD canvas as touch.
pub fn hit(click:Option<(f32,f32)>,rect:[f32;4])->bool{unsafe{
 let Some((x,y))=click else{return false;};let s=&*STATE.0.get();if s.owner==0{return false;}
 let io=forge::imgui::get_io();let scale=(io.DisplaySize.x/1280.0).min(io.DisplaySize.y/720.0);
 let mx=(x-(io.DisplaySize.x-1280.0*scale)/2.0)/scale;let my=(y-(io.DisplaySize.y-720.0*scale)/2.0)/scale;
 let sx=f32::from_bits(get(s.message+0x10));let sy=f32::from_bits(get(s.message+0x24));if sx<=0.0||sy<=0.0{return false;}
 let px=(mx-f32::from_bits(get(s.message+0x40)))/sx;let py=(my-f32::from_bits(get(s.message+0x44)))/sy;
 px>=rect[0]&&px<rect[0]+rect[2]&&py>=rect[1]&&py<rect[1]+rect[3]
}}
