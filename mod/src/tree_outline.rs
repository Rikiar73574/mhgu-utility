//! Family-scoped expansion state; catalog identities and crafting data are untouched.
use core::cell::UnsafeCell;
use super::{Ui,world};
const BYTES:usize=1500;
struct State{family:usize,end:usize,filtered:bool,selected:usize,recipe:usize,closed:[u8;BYTES]}
struct Local(UnsafeCell<State>);unsafe impl Sync for Local{}
static STATE:Local=Local(UnsafeCell::new(State{family:usize::MAX,end:0,filtered:false,selected:usize::MAX,recipe:0,closed:[0;BYTES]}));
fn state()->&'static mut State{unsafe{&mut*STATE.0.get()}}
fn set(id:usize,closed:bool){if let Some(v)=state().closed.get_mut(id/8){let bit=1<<(id%8);if closed{*v|=bit;}else{*v&=!bit;}}}
pub fn is_open(id:usize)->bool{state().closed.get(id/8).is_none_or(|v|v&(1<<(id%8))==0)}
fn reveal(u:&Ui){let mut id=u.results[u.selected]as usize;while world::TREE[id].parent>=0{id=world::TREE[id].parent as usize;set(id,false);}}
pub fn prepare(u:&Ui){if u.count==0{return;}let selected=u.results[u.selected]as usize;let family=super::layout::root(selected);let filtered=u.len>0;
 if state().family!=family||state().filtered!=filtered{let end=(family+1..world::TREE.len()).find(|&i|world::TREE[i].parent<0).unwrap_or(world::TREE.len());let s=state();s.family=family;s.end=end;s.filtered=filtered;s.closed.fill(0);if !filtered{for id in family..end{if world::TREE[id].depth>=4{set(id,true);}}}}
 if state().selected!=selected{state().selected=selected;state().recipe=0;}reveal(u);
}
pub fn has_children(u:&Ui,id:usize)->bool{u.results[..u.count].iter().any(|&i|world::TREE[i as usize].parent==id as i32)}
pub fn visible(u:&Ui,id:usize)->bool{if id<state().family||id>=state().end{return false;}let mut id=id;while world::TREE[id].parent>=0{id=world::TREE[id].parent as usize;if (u.len==0||u.results[..u.count].contains(&(id as u16)))&&!is_open(id){return false;}}true}
pub fn toggle(u:&Ui,id:usize){prepare(u);if has_children(u,id){set(id,is_open(id));}}
pub fn expand(u:&Ui,all:bool){prepare(u);for id in state().family..state().end{set(id,!all&&u.len==0&&world::TREE[id].depth>=4);}reveal(u);}
pub fn toggle_all(u:&Ui){prepare(u);let all=u.results[..u.count].iter().copied().filter(|&id|visible(u,id as usize)&&has_children(u,id as usize)).all(|id|is_open(id as usize));expand(u,!all);}
pub fn move_rows(u:&mut Ui,down:bool,step:usize){prepare(u);let mut ordinal:usize=0;let mut selected:usize=0;for(i,&id)in u.results[..u.count].iter().enumerate(){if visible(u,id as usize){if i==u.selected{selected=ordinal;}ordinal+=1;}}let target=if down{selected.saturating_add(step).min(ordinal.saturating_sub(1))}else{selected.saturating_sub(step)};let mut ordinal=0;let mut next=u.selected;for(i,&id)in u.results[..u.count].iter().enumerate(){if visible(u,id as usize){if ordinal==target{next=i;break;}ordinal+=1;}}u.selected=next;}
pub fn recipe()->usize{state().recipe}pub fn set_recipe(index:usize){state().recipe=index;}
#[cfg(test)]pub fn reset(){state().family=usize::MAX;state().selected=usize::MAX;state().closed.fill(0);}
