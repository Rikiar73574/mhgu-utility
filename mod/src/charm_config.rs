//! Town-only target editor. No filesystem operations from the timed overlay.
use core::cell::UnsafeCell;
use crate::{charm_targets::{self as targets,Rule,CAPACITY},charm_rng};
pub struct State{pub tier:u16,pub screen:u8,pub selected:usize,pub field:usize,pub draft:Rule,pub editing:usize,pub picker:[u8;206],pub picker_len:usize,pub second:bool,pub status:&'static str}
struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}
static STATE:Local=Local(UnsafeCell::new(State{tier:354,screen:0,selected:0,field:0,draft:Rule{item:354,trees:[18,0],points:[7,0],slots:2,enabled:true},editing:usize::MAX,picker:[0;206],picker_len:0,second:false,status:""}));
pub fn state()->&'static State{unsafe{&*STATE.0.get()}}
fn mutable()->&'static mut State{unsafe{&mut*STATE.0.get()}}
pub fn open(){targets::load();let s=mutable();s.screen=0;s.selected=0;s.status="";}
pub fn back()->bool{let s=mutable();if s.screen==3{s.screen=0;s.selected=0;true}else if s.screen==2{s.screen=1;true}else if s.screen==1{s.screen=0;s.selected=0;true}else{false}}
pub fn rows()->([usize;CAPACITY],usize){let s=state();let p=targets::preferences();let mut rows=[0;CAPACITY];let mut n=0;for i in 0..p.len{if p.rules[i].item==s.tier{rows[n]=i;n+=1;}}(rows,n)}
fn persist(p:targets::Preferences)->bool{let ok=targets::save(p);mutable().status=if ok{"Saved"}else{"Could not save targets. In-memory settings were kept."};ok}
fn picker(second:bool){let s=mutable();s.second=second;s.screen=2;s.picker_len=0;for tree in 0..=205{if tree==0&&!second{continue;}if tree!=0&&(!charm_rng::skill_allowed(s.tier,tree)||tree==s.draft.trees[(!second)as usize]){continue;}s.picker[s.picker_len]=tree;s.picker_len+=1;}s.picker[..s.picker_len].sort_unstable_by_key(|&id|crate::set_data::TREE_NAMES[id as usize]);s.selected=s.picker[..s.picker_len].iter().position(|&v|v==s.draft.trees[second as usize]).unwrap_or(0);}
/// Commands shared by native-pad and mouse routes.
pub fn command(cmd:u8,index:usize){let p=targets::preferences();match cmd{
 0=>if index<p.len{let s=mutable();s.draft=p.rules[index];s.editing=index;s.screen=1;s.field=0;s.status="";},
 1=>if index<p.len{let mut next=p;next.rules[index].enabled=!next.rules[index].enabled;persist(next);},
 2=>{if p.len==CAPACITY{mutable().status="Target limit reached. Delete a target before adding another.";return;}let s=mutable();s.editing=usize::MAX;s.draft=Rule{item:s.tier,trees:[18,0],points:[1,0],slots:0,enabled:true};s.screen=1;s.field=0;s.status="";},
 3=>{let mut next=p;if next.reset_tier(state().tier){if persist(next){mutable().selected=0;}}else{mutable().status="Not enough target slots to restore this tier.";}},
 4=>{mutable().field=index;match index{0=>{let enabled=!state().draft.enabled;mutable().draft.enabled=enabled;},1=>picker(false),3=>picker(true),6=>command(6,0),7=>command(7,0),_=>{}}},
 5=>{let field=index/2;let add=index&1!=0;let s=mutable();s.field=field;match field{0=>s.draft.enabled=!s.draft.enabled,2|4=>{let i=(field==4)as usize;if i==1&&s.draft.trees[1]==0{return;}s.draft.points[i]=(s.draft.points[i]+if add{1}else{-1}).clamp(1,31);},5=>s.draft.slots=if add{(s.draft.slots+1).min(3)}else{s.draft.slots.saturating_sub(1)},_=>{}}},
 6=>{let s=state();if !s.draft.attainable(){mutable().status="This combination cannot be obtained from the selected tier.";return;}let mut next=p;let index=if s.editing==usize::MAX{if next.len==CAPACITY{return;}let n=next.len;next.len+=1;n}else{s.editing};next.rules[index]=s.draft;if persist(next){let s=mutable();s.screen=0;s.selected=0;}},
 7=>{let editing=state().editing;if editing==usize::MAX{back();return;}let mut next=p;for i in editing+1..next.len{next.rules[i-1]=next.rules[i];}next.len-=1;if persist(next){let s=mutable();s.screen=0;s.selected=0;}},
 8=>if index<state().picker_len{let s=mutable();let i=s.second as usize;s.draft.trees[i]=s.picker[index];s.draft.points[i]=if s.draft.trees[i]==0{0}else{s.draft.points[i].max(1)};s.screen=1;},
 9=>if (353..=356).contains(&(index as u16)){let s=mutable();s.tier=index as u16;s.selected=0;s.screen=0;s.status="";},
 10=>{back();},11=>{let s=mutable();s.selected=if index!=0{(s.selected+10).min(s.picker_len.saturating_sub(1))}else{s.selected.saturating_sub(10)};},12=>{let mut next=p;next.input_lead_ms=if index!=0{(next.input_lead_ms+25).min(500)}else{next.input_lead_ms.saturating_sub(25)};persist(next);},13=>{let s=mutable();s.screen=3;s.field=0;},14=>{let field=index/2;let add=index&1!=0;let mut next=p;match field{0=>next.slowdown_enabled=!next.slowdown_enabled,1=>next.slowdown_fps=if add{(next.slowdown_fps+1).min(10)}else{next.slowdown_fps.saturating_sub(1).max(5)},2=>next.slowdown_window_ms=if add{(next.slowdown_window_ms+500).min(10_000)}else{next.slowdown_window_ms.saturating_sub(500).max(500)},_=>return,}mutable().field=field;persist(next);},_=>{}}
}
pub fn input(p:u32){let screen=state().screen;let down=p&(1<<15)!=0;let up=p&(1<<13)!=0;let confirm=p&1!=0;match screen{
 0=>{let(rows,n)=rows();let s=mutable();s.selected=if down{(s.selected+1).min(n+1)}else if up{s.selected.saturating_sub(1)}else{s.selected.min(n+1)};if s.selected==n+1{if confirm{command(13,0);}}else if s.selected==n{if p&((1<<12)|(1<<14))!=0{command(12,(p&(1<<14)!=0)as usize);}}else{let index=rows[s.selected];if confirm{command(0,index);}if p&(1<<2)!=0{command(1,index);}}if p&(1<<3)!=0{command(2,0);}if p&((1<<8)|(1<<9))!=0{let tier=state().tier;command(9,if p&(1<<9)!=0{353+(tier-352)%4}else{353+(tier-350)%4}as usize);}},
 1=>{let s=mutable();s.field=if down{(s.field+1).min(7)}else if up{s.field.saturating_sub(1)}else{s.field};let field=s.field;if p&((1<<12)|(1<<14))!=0{command(5,field*2+(p&(1<<14)!=0)as usize);}if confirm{command(4,field);}},
 3=>{let s=mutable();s.field=if down{(s.field+1).min(3)}else if up{s.field.saturating_sub(1)}else{s.field};let field=s.field;if field==3{if confirm{back();}}else if p&((1<<12)|(1<<14))!=0||confirm{command(14,field*2+(p&(1<<14)!=0||confirm)as usize);}},
 _=>{let s=mutable();let jump=if p&((1<<12)|(1<<14))!=0{10}else{1};s.selected=if down||p&(1<<14)!=0{(s.selected+jump).min(s.picker_len.saturating_sub(1))}else if up||p&(1<<12)!=0{s.selected.saturating_sub(jump)}else{s.selected};if confirm{command(8,s.selected);}}
}}

pub fn scroll(down:bool,steps:usize){for _ in 0..steps{input(if down{1<<15}else{1<<13});}}
