use super::*;
use crate::{charm_config as config,charm_targets as targets};
fn name(tree:u8)->&'static str{crate::set_data::TREE_NAMES.get(tree as usize).copied().unwrap_or("None")}
fn label(r:targets::Rule)->Text{let mut t=Text::new();let _=write!(t,"{} +{}",name(r.trees[0]),r.points[0]);if r.trees[1]!=0{let _=write!(t,"  +  {} +{}",name(r.trees[1]),r.points[1]);}let _=write!(t,"   /   {}+ slots",r.slots);t}
fn action(c:&Canvas,x:f32,y:f32,w:f32,label:&str,cmd:u8,index:usize,selected:bool){c.card(x,y,w,34.0,selected);let key=match cmd{2=>Some(0),6|7|13=>Some(3),10=>Some(2),_=>None};let inset=key.map_or(0.0,|key|c.prompt(key,x+8.0,y+5.0,24.0));c.text(x+10.0+inset,y+8.0,label,TEXT,16.0);c.hit(x,y,w,34.0,Action::Charm(cmd,index));}
fn numeric(c:&Canvas,y:f32,field:usize,value:i32){let mut t=Text::new();let _=write!(t,"{}",value);c.text(1050.0,y+10.0,t.str(),GOLD,20.0);for (add,x)in [(false,1128.0),(true,1174.0)]{c.card(x,y+4.0,36.0,30.0,false);c.rect(x+9.0,y+18.0,18.0,2.0,GOLD);if add{c.rect(x+17.0,y+10.0,2.0,18.0,GOLD);}c.hit(x,y+4.0,36.0,30.0,Action::Charm(5,field*2+add as usize));}}
pub(super)fn draw(c:&Canvas){let s=config::state();let p=targets::preferences();
 if s.screen==0{
  for (i,title)in ["Mystery","Shining / Luminous","Timeworn / Gleaming","Enduring / Ancient"].iter().enumerate(){action(c,220.0+i as f32*257.0,125.0,248.0,title,9,353+i,s.tier as usize==353+i);}
  c.hint(930.0,175.0,"LT / RT: tier",MUTED,16.0);
  c.text(230.0,175.0,"Any enabled target may match. Points and slots are minimums.",MUTED,17.0);
  let(rows,n)=config::rows();let start=(s.selected.min(n.saturating_sub(1))/8)*8;
  for (line,i)in (start..(start+8).min(n)).enumerate(){let index=rows[i];let r=p.rules[index];let y=209.0+line as f32*50.0;c.card(225.0,y,1008.0,43.0,i==s.selected);c.hit(225.0,y,1008.0,43.0,Action::Charm(0,index));
   c.rect(240.0,y+13.0,16.0,1.0,MUTED);c.rect(240.0,y+28.0,16.0,1.0,MUTED);c.rect(240.0,y+13.0,1.0,16.0,MUTED);c.rect(255.0,y+13.0,1.0,16.0,MUTED);if r.enabled{c.line(242.0,y+20.0,247.0,y+26.0,GOLD);c.line(247.0,y+26.0,254.0,y+15.0,GOLD);}c.hit(234.0,y+5.0,34.0,33.0,Action::Charm(1,index));
   c.text(278.0,y+13.0,label(r).str(),if r.enabled{TEXT}else{MUTED},18.0);if i==s.selected{c.hint(1010.0,y+13.0,"X  Toggle",MUTED,16.0);}c.hint(1145.0,y+13.0,"B  Edit",MUTED,16.0);
  }
  if n==0{c.text(245.0,230.0,"No targets in this tier. Add one or restore its presets.",MUTED,19.0);}
  c.card(225.0,620.0,1008.0,43.0,s.selected==n);c.text(240.0,632.0,"Input lead (ms)",TEXT,18.0);let mut lead=Text::new();let _=write!(lead,"{}",p.input_lead_ms);c.text(1050.0,632.0,lead.str(),GOLD,20.0);
  for(add,x)in[(false,1128.0),(true,1174.0)]{c.card(x,626.0,36.0,30.0,false);c.rect(x+9.0,640.0,18.0,2.0,GOLD);if add{c.rect(x+17.0,632.0,2.0,18.0,GOLD);}c.hit(x,626.0,36.0,30.0,Action::Charm(12,add as usize));}
  action(c,230.0,690.0,250.0,"Add custom target",2,0,false);action(c,505.0,690.0,290.0,"Restore this tier's presets",3,0,false);action(c,820.0,690.0,410.0,"Slowdown settings",13,0,s.selected==n+1);
 }else if s.screen==1{
  let mut head=Text::new();let _=write!(head,"Edit target — {}",targets::tier_name(s.tier));c.text(235.0,133.0,head.str(),GOLD,23.0);
  for (field,title)in ["Enabled","Primary skill","Minimum primary points","Second skill (optional)","Minimum second points","Minimum slots"].iter().enumerate(){let y=180.0+field as f32*50.0;c.card(235.0,y,990.0,40.0,field==s.field);c.text(250.0,y+10.0,title,TEXT,18.0);c.hit(235.0,y,990.0,40.0,Action::Charm(4,field));
   match field{0=>c.text(1060.0,y+10.0,if s.draft.enabled{"Enabled"}else{"Disabled"},GOLD,18.0),1|3=>{let i=(field==3)as usize;c.text(700.0,y+10.0,name(s.draft.trees[i]),GOLD,18.0);c.line(1185.0,y+15.0,1193.0,y+23.0,GOLD);c.line(1193.0,y+23.0,1201.0,y+15.0,GOLD);},2|4=>numeric(c,y,field,s.draft.points[(field==4)as usize]as i32),_=>numeric(c,y,field,s.draft.slots as i32)}
  }
  action(c,240.0,505.0,350.0,"Save target",6,0,s.field==6);action(c,630.0,505.0,350.0,if s.editing==usize::MAX{"Discard custom target"}else{"Delete target"},7,0,s.field==7);
  c.text(240.0,563.0,"Both chosen skills must be on the same charm. Better values also match.",MUTED,17.0);c.text(240.0,597.0,"Save keeps this target across game launches. Back cancels this edit.",MUTED,17.0);
 }else if s.screen==3{
  c.text(235.0,133.0,"Automatic slowdown",GOLD,24.0);
  for(field,title)in["Enabled near selected charm","Slowdown FPS (5–10)","Slowdown window (milliseconds)"].iter().enumerate(){let y=190.0+field as f32*65.0;c.card(235.0,y,990.0,45.0,s.field==field);c.text(250.0,y+13.0,title,TEXT,18.0);
   if field==0{c.text(1050.0,y+13.0,if p.slowdown_enabled{"On"}else{"Off"},GOLD,19.0);c.hit(235.0,y,990.0,45.0,Action::Charm(14,0));}else{let mut value=Text::new();let _=write!(value,"{}",if field==1{p.slowdown_fps}else{p.slowdown_window_ms});c.text(1050.0,y+13.0,value.str(),GOLD,20.0);for(add,x)in[(false,1128.0),(true,1174.0)]{c.card(x,y+7.0,36.0,30.0,false);c.rect(x+9.0,y+21.0,18.0,2.0,GOLD);if add{c.rect(x+17.0,y+13.0,2.0,18.0,GOLD);}c.hit(x,y+7.0,36.0,30.0,Action::Charm(14,field*2+add as usize));}}
  }
  c.text(240.0,430.0,"Appraise stays manual. Saved FPS settings are never changed.",MUTED,18.0);
  c.text(240.0,470.0,"Normal FPS returns on close, appraisal, a missed or distant target.",MUTED,18.0);
  c.text(240.0,510.0,"Slowdown is skipped if the selected target would exceed the timer.",MUTED,18.0);
  action(c,240.0,580.0,300.0,"Back",10,0,s.field==3);
 }else{
  c.text(235.0,132.0,if s.second{"Choose second skill"}else{"Choose primary skill"},GOLD,24.0);c.text(235.0,169.0,"Skills available in this charm tier",MUTED,17.0);
  let start=(s.selected/12)*12;for i in start..(start+12).min(s.picker_len){let y=202.0+(i-start)as f32*36.0;c.card(235.0,y,990.0,31.0,i==s.selected);c.text(250.0,y+6.0,if s.picker[i]==0{"None"}else{name(s.picker[i])},TEXT,17.0);c.hit(235.0,y,990.0,31.0,Action::Charm(8,i));}
  action(c,240.0,657.0,180.0,"Previous page",11,0,false);action(c,450.0,657.0,180.0,"Next page",11,1,false);action(c,670.0,657.0,180.0,"Back",10,0,false);
 }
 if !s.status.is_empty(){c.text(235.0,730.0,s.status,CYAN,15.0);}else if targets::failed(){c.text(235.0,730.0,"Target file could not be loaded or saved. Check the log; cached targets remain.",GOLD,15.0);}
}
