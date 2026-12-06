//! Full-window Set Builder. Uses the same native frames, font and socket icons.
use super::*;
use crate::{set_builder as builder,set_data as data,set_player as player,set_saved as saved,set_workbench as bench};
use bench::Screen;
#[path="set_sharpness.rs"]mod sharpness;

fn button(c:&Canvas,x:f32,y:f32,w:f32,label:&str,cmd:u8,index:usize,selected:bool){c.card(x,y,w,34.0,selected);c.hint(x+10.0,y+8.0,label,TEXT,16.0);c.hit(x,y,w,34.0,Action::Workbench(cmd,index));}
// Face buttons use native artwork; shoulder/stick glyphs share its atlas.
// Keep key labels separate from action labels so both remain readable/clickable.
fn prompt(c:&Canvas,key:usize,x:f32,y:f32)->f32{c.prompt(key,x,y,24.0)}

fn action_button(c:&Canvas,x:f32,y:f32,w:f32,label:&str,cmd:u8,index:usize,key:usize){
 c.card(x,y,w,34.0,false);let inset=prompt(c,key,x+8.0,y+5.0);c.text(x+8.0+inset,y+9.0,label,TEXT,16.0);c.hit(x,y,w,34.0,Action::Workbench(cmd,index));
}
fn profile(c:&Canvas){let p=player::snapshot();let mut village=Text::new();if let Some(n)=p.village_stars{let _=write!(village,"{}",n);}else{let _=write!(village,"?");}let mut line=Text::new();let _=write!(line,"{}  -  HR {}  -  Village {}  -  {} Charms",if p.hunter==Some(1){"GN"}else{"BL"},p.hr.unwrap_or(0),village.str(),p.charm_count);c.text(700.0,73.0,line.str(),GOLD,15.0);}

pub(super)fn draw(c:&Canvas,u:&mut Ui){
 c.rect(0.0,0.0,1280.0,800.0,BG);c.frame(0,0.0,0.0,1280.0,800.0,u32::MAX);
 let p=c.v(8.0,6.0);crate::game_ui::title(&c.d,[p.x,p.y,1264.0*c.s,39.0*c.s]);
 c.heading(25.0,14.0,"Set Builder",22.0);let back=prompt(c,2,1150.0,11.0);c.text(1150.0+back,17.0,"Back",MUTED,15.0);c.hit(1144.0,5.0,100.0,35.0,Action::Back);
 let screen=bench::state().nav.screen;let active=match screen{Screen::Search=>0,Screen::Settings=>1,_=>2};
 if !c.desktop{prompt(c,4,28.0,68.0);}prompt(c,5,650.0,68.0);
 for(i,name)in["Search","Settings","Saved builds"].iter().enumerate(){button(c,65.0+i as f32*192.0,63.0,178.0,name,0,i,i==active);}
 profile(c);c.line(20.0,111.0,1260.0,111.0,EDGE);c.clip(20.0,114.0,1240.0,630.0);
 if bench::state().nav.renaming{name_editor(c,u);}
 else if let Some(id)=builder::state().effect{effect(c,id);}
 else if bench::state().comparing{comparison(c);}
 else if bench::state().nav.dropdown.is_some(){settings(c);}
 else{match screen{Screen::Settings=>settings(c),Screen::Saved=>saved(c),Screen::Search|Screen::SavedDetail=>{if builder::state().show_results{result(c);}else if u.typing{keyboard(c,u);}else{choose(c,u);}}}}
 c.endclip();desktop::apply(u,c.action.get());
}

fn choose(c:&Canvas,u:&Ui){
 let s=builder::state();let focus=bench::state().search_control;
 c.text(32.0,170.0,"Required skills",CYAN,23.0);
 let mut selected=Text::new();let _=write!(selected,"Optional: select up to 6 skills ({} / 6)",s.goal_count);c.text(34.0,204.0,selected.str(),MUTED,14.0);
 for(i,&id)in s.goals[..s.goal_count].iter().enumerate(){let y=234.0+i as f32*40.0;c.card(30.0,y,322.0,35.0,false);c.clip(39.0,y,278.0,35.0);c.text(42.0,y+9.0,data::ACTIVATIONS[id].name,GOLD,15.0);c.endclip();c.line(330.0,y+12.0,340.0,y+22.0,MUTED);c.line(340.0,y+12.0,330.0,y+22.0,MUTED);c.hit(30.0,y,322.0,35.0,Action::BuilderSelect(id));}
 if s.goal_count==0{c.text(34.0,244.0,"No required skills selected",MUTED,15.0);}
 let prefs=saved::preferences();
 c.card(30.0,500.0,322.0,36.0,focus==Some(0));c.rect(42.0,509.0,18.0,18.0,if prefs.suggest_weapons{GOLD}else{MUTED});c.rect(44.0,511.0,14.0,14.0,BG);
 if prefs.suggest_weapons{c.line(46.0,518.0,50.0,522.0,GOLD);c.line(50.0,522.0,57.0,514.0,GOLD);}
 c.text(70.0,510.0,"Suggest weapons",TEXT,15.0);prompt(c,if focus==Some(0){3}else{9},317.0,506.0);c.hit(30.0,500.0,322.0,36.0,Action::Workbench(28,0));
 c.text(34.0,548.0,"Weapon target",MUTED,13.0);c.card(30.0,568.0,322.0,36.0,focus==Some(1));
 let target=bench::weapon_target_name(prefs.weapon_target);let icon=crate::ui_pixels::stat(target);if let Some(icon)=icon{c.sprite(icon,43.0,575.0,21.0);}c.text(if icon.is_some(){73.0}else{44.0},579.0,target,if prefs.suggest_weapons{GOLD}else{MUTED},16.0);prompt(c,if focus==Some(1){3}else{8},287.0,574.0);c.line(325.0,580.0,332.0,587.0,GOLD);c.line(332.0,587.0,339.0,580.0,GOLD);c.hit(30.0,568.0,322.0,36.0,Action::Workbench(29,0));
 c.card(30.0,638.0,322.0,34.0,focus==Some(2));let inset=prompt(c,0,38.0,643.0);c.text(38.0+inset,647.0,if builder::automatic_damage(){"Find recommended builds"}else{"Search available equipment"},TEXT,16.0);c.hit(30.0,638.0,322.0,34.0,Action::Workbench(18,0));
 c.paragraph(34.0,689.0,315.0,if builder::automatic_damage(){"Ranks by sharpening-cycle damage; priorities break ties."}else{s.status},MUTED,13.0,0,3);
 let query=core::str::from_utf8(&u.query[..u.len]).unwrap_or("");c.card(382.0,164.0,864.0,37.0,u.pc_search);c.text(395.0,174.0,if query.is_empty(){"Type to search skills..."}else{query},MUTED,17.0);c.hit(382.0,164.0,864.0,37.0,Action::Search);
 prompt(c,6,382.0,211.0);prompt(c,7,1220.0,211.0);let mut x=416.0;for(i,category)in bench::SkillCategory::ALL.iter().enumerate(){let width=[82.0,210.0,150.0,150.0,170.0][i];c.card(x,207.0,width,32.0,*category==bench::state().skill_category);c.text(x+13.0,215.0,category.label(),if *category==bench::state().skill_category{GOLD}else{TEXT},16.0);c.hit(x,207.0,width,32.0,Action::Workbench(27,i));x+=width+8.0;}
 let start=u.selected/builder::SKILL_PAGE*builder::SKILL_PAGE;
 for(i,&id)in u.results[..u.count].iter().enumerate().skip(start).take(builder::SKILL_PAGE){let id=id as usize;let a=&data::ACTIVATIONS[id];let position=i-start;let x=382.0+(position/12)as f32*429.0;let y=250.0+(position%12)as f32*35.0;let checked=builder::selected(id);c.card(x,y,413.0,32.0,focus.is_none()&&i==u.selected);
  c.rect(x+16.0,y+7.0,18.0,18.0,if checked{GOLD}else{MUTED});c.rect(x+18.0,y+9.0,14.0,14.0,BG);
  if checked{c.line(x+20.0,y+16.0,x+24.0,y+20.0,GOLD);c.line(x+24.0,y+20.0,x+31.0,y+12.0,GOLD);}
  c.clip(x+48.0,y+3.0,321.0,28.0);c.text(x+52.0,y+8.0,a.name,if checked{GOLD}else{TEXT},17.0);c.endclip();if focus.is_none()&&i==u.selected{prompt(c,3,x+378.0,y+4.0);}c.hit(x,y,413.0,32.0,Action::BuilderSelect(id));
 }
 if u.count==0{c.text(398.0,271.0,"No matching skills",MUTED,17.0);}
 c.rect(1235.0,250.0,9.0,417.0,EDGE);
 let visible=builder::SKILL_PAGE.min(u.count);let thumb=if u.count==0{417.0}else{(417.0*visible as f32/u.count as f32).max(22.0)};
 let offset=if u.count<=visible{0.0}else{(417.0-thumb)*(start as f32/(u.count-visible)as f32).min(1.0)};c.rect(1236.0,250.0+offset,7.0,thumb,GOLD);
 let mut page=Text::new();let _=write!(page,"{}-{} / {} skills",if u.count==0{0}else{start+1},(start+builder::SKILL_PAGE).min(u.count),u.count);c.text(385.0,688.0,page.str(),MUTED,14.0);
}

// Only effects that remain accurate in a few words belong beside the total.
fn brief_effect(id:usize)->Option<&'static str>{Some(match data::ACTIVATIONS[id].name{
 "Attack Up (S)"=>"Raw attack +10","Attack Up (M)"=>"Raw attack +15","Attack Up (L)"=>"Raw attack +20",
 "Attack Down (S)"=>"Raw attack -5","Attack Down (M)"=>"Raw attack -10","Attack Down (L)"=>"Raw attack -15",
 "Critical Eye +1"=>"Affinity +10%","Critical Eye +2"=>"Affinity +20%","Critical Eye +3"=>"Affinity +30%",
 "Critical Eye -1"=>"Affinity -5%","Critical Eye -2"=>"Affinity -10%","Critical Eye -3"=>"Affinity -15%",
 "Weakness Exploit"=>"Weak-point affinity +50%","Critical Boost"=>"Raw criticals ×1.4",
 "Health +20"=>"Max HP +20","Health +50"=>"Max HP +50","Health -10"=>"Max HP -10","Health -30"=>"Max HP -30",
 "Earplugs"=>"Blocks small roars","HG Earplugs"=>"Blocks all roars","Tremor Res"=>"Negates tremors","Speed Sharpening"=>"One-stroke sharpening",_=>return None})}
fn skill_details(c:&Canvas,id:usize,mut y:f32)->f32{
 let mut buf=[0;4096];let native=crate::skill_text::unpack(data::SKILL_TEXT,data::SKILL_BLOCKS,data::NATIVE_EFFECTS[id],&mut buf).unwrap_or("");
 let n=c.paragraph(563.0,y,657.0,native,MUTED,11.0,0,8);y+=n as f32*15.0+3.0;
 let tree=data::ACTIVATIONS[id].tree;
 for (i,a)in data::ACTIVATIONS.iter().enumerate().filter(|(_,a)|a.tree==tree&&(a.points>0||data::ACTIVATIONS[id].points<0)){let mut label=Text::new();let _=write!(label,"{} pts - {}: ",a.points,a.name);let width=crate::game_ui::width(10.0,label.str());c.text(563.0,y,label.str(),GOLD,10.0);let mut effects=[0;4096];let text=brief_effect(i).unwrap_or_else(||skill_effect(i,&mut effects));let n=c.paragraph(563.0+width,y,657.0-width,text,MUTED,10.0,0,12);y+=n as f32*14.0;}
 y+5.0
}

fn result_jewels(c:&Canvas,r:&crate::set_solver::Solution,slot:usize,y:f32,total:u8,used:u8,torso:i16){
 if total==0{return;}
 let placements=&r.jewels[..r.jewel_count as usize];let count=placements.iter().filter(|p|p.gear as usize==slot).count();let mut widths=[0.0f32;3];
 for (i,p)in placements.iter().filter(|p|p.gear as usize==slot).enumerate(){let d=&data::DECO[builder::jewel_id(p.jewel as usize)];let mut width=crate::game_ui::width(10.0,catalog::ENTRIES[d.entry as usize].name).max(d.slots as f32*19.0);
  for &(tree,value)in &data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize]{let mut points=Text::new();let _=write!(points,"{} {:+}",data::TREE_NAMES[tree as usize],value);if slot==1&&torso>0{let _=write!(points," {:+} (Torso Up)",i16::from(value)*torso);}width=width.max(crate::game_ui::width(9.0,points.str()));}widths[i]=width+12.0;
 }
 if total>used{widths[count]=(total-used)as f32*19.0+12.0;}let sum=widths.iter().sum::<f32>();if sum>210.0{for width in &mut widths{*width*=210.0/sum;}}let mut x=302.0;let mut group=0;
 for p in placements.iter().filter(|p|p.gear as usize==slot){let d=&data::DECO[builder::jewel_id(p.jewel as usize)];let width=widths[group];set_slots(c,x,y-1.0,d.slots,d.slots);
  c.clip(x,y+15.0,width-4.0,14.0);c.text(x,y+16.0,catalog::ENTRIES[d.entry as usize].name,TEXT,10.0);c.endclip();
  for (i,&(tree,value))in data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize].iter().enumerate(){let mut points=Text::new();let _=write!(points,"{} {:+}",data::TREE_NAMES[tree as usize],value);if slot==1&&torso>0{let _=write!(points," {:+} (Torso Up)",i16::from(value)*torso);}c.clip(x,y+30.0+i as f32*12.0,width-4.0,12.0);c.text(x,y+31.0+i as f32*12.0,points.str(),MUTED,9.0);c.endclip();}x+=width;group+=1;
 }
 if total>used{set_slots(c,x,y-1.0,total-used,0);}
}

// A fixed 450-unit scale keeps gauge lengths comparable between weapons.
fn result_sharpness(c:&Canvas,kind:u8,rows:&[[u8;7];3],points:&[i16;206]){
 let Some(g)=sharpness::gauge(kind,rows,points[35])else{return;};
 let colors=[0xff4444bb,0xff268ae2,0xff4cd9e7,0xff65b56b,0xffd69958,0xffeeece6,0xffcd77b2];
 let names=["Red","Orange","Yellow","Green","Blue","White","Purple"];
 let modified=points[36]>=10||points[36]<=-10;let polished=points[38]>=10;
 let mut label=Text::new();
 if polished{let _=write!(label,"{} sharpness",names[g.top]);}else{let(hits,average)=sharpness::ordinary_contacts(g.units[g.top],points[36]);let _=write!(label,"{}: {}{} hits",names[g.top],if average{"~"}else{""},hits);}
 if points[35]>=10{let _=write!(label," - Sharpness +{}",if points[35]>=15{2}else{1});}
 c.text(945.0,203.0,label.str(),TEXT,11.0);c.rect(944.0,221.0,286.0,13.0,EDGE);c.rect(946.0,223.0,282.0,9.0,BG);
 let mut x=946.0;for(i,&units)in g.units.iter().enumerate(){if units>0{let width=f32::from(units)*282.0/450.0;c.rect(x,223.0,width,9.0,colors[i]);x+=width;}}
 let columns=g.units.iter().filter(|&&n|n>0).count();let mut column=0;
 for(i,&units)in g.units.iter().enumerate().filter(|(_,n)|**n>0){let x=946.0+column as f32*282.0/columns as f32;column+=1;
  let mut n=Text::new();
  if modified||polished{let _=write!(n,"{}{}u",["R","O","Y","G","B","W","P"][i],units);}else{let _=write!(n,"{}{}",["R","O","Y","G","B","W","P"][i],units);}
  c.text(x,240.0,n.str(),colors[i],10.0);
  if modified&&!polished{let(hits,expected)=sharpness::ordinary_contacts(units,points[36]);n=Text::new();let _=write!(n,"{}{}h",if expected{"~"}else{""},hits);c.text(x,258.0,n.str(),colors[i],10.0);}
 }
 let y=if modified||polished{274.0}else{258.0};
 c.text(946.0,y,if polished{"Units; hit count varies with Heavy Polish"}else if points[36]>=10{"u: units; h: hits (~ Razor Sharp average)"}else if points[36]<=-10{"u: units; h: hits (Blunt Edge x2)"}else{"Hits per color - base cost 1"},MUTED,9.0);
 c.text(946.0,y+13.0,"No bounces / special moves",MUTED,9.0);
}

fn result(c:&Canvas){
 builder::refresh_summary();let s=builder::state();let Some(r)=s.results.get(s.result).filter(|_|s.result<s.count).and_then(|r|r.as_ref())else{c.paragraph(34.0,210.0,1195.0,s.status,TEXT,20.0,0,4);let mut progress=Text::new();let _=write!(progress,"{:.1} / 60s - {} steps - {}",s.search.elapsed,s.visited,builder::stage());c.text(35.0,325.0,progress.str(),MUTED,16.0);action_button(c,810.0,690.0,433.0,"Pause / continue search",18,0,0);return;};
 if !s.skills&&s.piece==7{c.rect(59.0,125.0,1025.0,27.0,0xff274653);}
 let mut head=Text::new();let _=write!(head,"Build {} / {}   {} active skills   {:.1} / 60s",s.result+1,s.count,s.active_count,s.search.elapsed);prompt(c,6,30.0,125.0);c.text(63.0,129.0,head.str(),CYAN,21.0);
 c.hit(28.0,124.0,32.0,32.0,Action::BuilderResult(s.result.saturating_sub(1)));c.hit(1160.0,124.0,85.0,32.0,Action::BuilderResult((s.result+1).min(s.count-1)));
 prompt(c,7,1188.0,125.0);let mut progress=Text::new();if let Some((visited,total))=builder::weapon_search_progress(){let _=write!(progress,"{} - {} / {} weapons - {} steps",s.status,visited,total,s.visited);}else{let _=write!(progress,"{}   {} steps   {} / 5 {}",s.status,s.visited,s.search.variations,if builder::automatic_damage(){"damage variations"}else{"skill variations"});}c.text(34.0,154.0,progress.str(),MUTED,11.0);let(capacity,used)=builder::slots();c.card(28.0,167.0,500.0,487.0,false);c.card(545.0,167.0,701.0,487.0,false);
 c.text(42.0,174.0,"Pieces, sockets & jewels",GOLD,17.0);c.text(563.0,174.0,"Build status",GOLD,17.0);
 let mut defense=0;let mut missing=0;
 let torso=(0..5).filter(|&slot|slot!=1).filter_map(builder::armor_id).filter(|&id|{let a=&crate::armor_data::ARMOR[id];crate::armor_data::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize].iter().any(|&(t,v)|data::ARMOR_TREES[t as usize]==data::TORSO_UP&&v>0)}).count()as i16;
 let equipped=builder::result_weapon_node().filter(|&node|s.priority.is_some_and(|p|crate::world::TREE[node].kind==p.weapon));
 for slot in 0..7{let y=206.0+slot as f32*(57.0+40.0/6.0);let mut name=Text::new();
  if !s.skills&&s.piece==slot{c.rect(38.0,y-4.0,480.0,58.0,0xff274653);}
  if slot<5{c.sprite(crate::ui_pixels::ARMOR_ICONS[slot],42.0,y+8.0,26.0);}else if slot==6{c.icon(s.priority.map_or(0,|p|p.weapon.min(13))as usize,42.0,y+8.0,26.0);}else{c.sprite(crate::ui_pixels::TALISMAN,42.0,y+8.0,26.0);}
  if slot<5{let Some(id)=builder::armor_id(slot)else{continue;};let a=&crate::armor_data::ARMOR[id];defense+=u32::from(a.defense);let owned=builder::owns(id);if !owned{missing+=1;}
   c.clip(78.0,y-3.0,154.0,20.0);c.text(80.0,y,a.name,TEXT,14.0);c.endclip();
   let mut defense_label=Text::new();let _=write!(defense_label,"Def {}",a.defense);c.text(237.0,y+2.0,defense_label.str(),MUTED,11.0);
   let mut rarity=Text::new();let _=write!(rarity,"{} R{}",if a.rarity<=3{"LR"}else if a.rarity<=7{"HR"}else if a.rarity==11{"EX"}else{"G"},a.rarity);c.text(237.0,y+15.0,rarity.str(),MUTED,10.0);
   c.text(237.0,y+28.0,if owned{"Owned"}else if crate::wishlist::contains(crate::wishlist::ARMOR_BASE+id,0){"Wishlisted"}else{"Missing"},if owned{0xff9ecfb6}else{GOLD},8.0);
   for (i,&(t,v))in crate::armor_data::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize].iter().enumerate(){let mut points=Text::new();let tree=data::ARMOR_TREES[t as usize];if tree==data::TORSO_UP{let _=write!(points,"+1 chest copy");}else{let _=write!(points,"{} {:+}",data::TREE_NAMES[tree as usize],v);if slot==1&&torso>0{let _=write!(points," {:+} (Torso Up)",i16::from(v)*torso);}}c.text(80.0,y+23.0+i as f32*if a.skill_count>3{8.0}else{11.0},points.str(),MUTED,if a.skill_count>3{8.0}else{10.0});}
   c.hit(40.0,y-4.0,474.0,58.0,Action::Armor(id));
  }else if slot==5{if r.charm==0{c.text(80.0,y+16.0,"No charm required",TEXT,14.0);}else{let a=&player::snapshot().charms[r.charm as usize-1];let n=a.skills.iter().filter(|k|k.tree!=0).count();
    for (i,k)in a.skills.iter().filter(|k|k.tree!=0).enumerate(){name=Text::new();let _=write!(name,"{} {:+}",data::TREE_NAMES[k.tree as usize],k.points);c.clip(78.0,y-3.0,128.0,60.0);c.text(80.0,y+if n>1{7.0+i as f32*20.0}else{17.0},name.str(),TEXT,12.0);c.endclip();}
    if let Some((page,pages,row,column))=player::box_location(a.box_index,player::snapshot().capacity){let mut loc=Text::new();let _=write!(loc,"Box Page {}/{}",page,pages);c.text(211.0,y+11.0,loc.str(),MUTED,10.0);loc=Text::new();let _=write!(loc,"Row {} - Col {}",row,column);c.text(211.0,y+26.0,loc.str(),MUTED,10.0);}
   }
  }else{if let Some(node)=equipped{let w=&crate::world::TREE[node];let _=write!(name,"{} Lv{}",w.name,w.level);}else{let _=write!(name,"{}",bench::WEAPONS[s.priority.map_or(14,|p|p.weapon)as usize]);}c.clip(78.0,y-3.0,205.0,20.0);c.text(80.0,y,name.str(),TEXT,14.0);c.endclip();
   c.text(80.0,y+18.0,if equipped==builder::actual_weapon_node(){"Equipped"}else if equipped.is_some(){"Suggested"}else{"Profile"},0xff9ecfb6,10.0);
   if equipped.is_some(){c.hit(40.0,y-4.0,474.0,58.0,Action::BuilderWeapon);}
   if let Some(node)=equipped{let w=&crate::world::TREE[node];let affinity=crate::weapon_data::WEAPONS[node].stats.iter().find(|&&(key,_)|key=="Affinity").map_or("Unknown",|&(_,value)|value);let mut stats=Text::new();let _=write!(stats,"Base attack {} - Affinity {}",w.attack,affinity);c.paragraph(80.0,y+32.0,202.0,stats.str(),MUTED,10.0,0,2);}
  }
  result_jewels(c,r,slot,y,capacity[slot],used[slot],torso);if slot<6{c.line(40.0,y+56.0,514.0,y+56.0,EDGE);}
 }
 let expanded=crate::set_offense::effective_points(&s.totals.points);let effective=expanded.as_ref().unwrap_or(&s.totals.points);
 let mut stats_y=206.0;
 if let Some(node)=equipped.filter(|_|expanded.is_some()){let w=&crate::world::TREE[node];result_sharpness(c,w.kind,&w.sharp,effective);}
 if let Some(node)=equipped{let w=&crate::world::TREE[node];let affinity=crate::weapon_data::WEAPONS[node].stats.iter().find(|&&(k,_)|k=="Affinity").and_then(|&(_,v)|v.trim_end_matches('%').parse::<i16>().ok());let sharp=if w.kind<11{crate::set_efr::best_sharpness(&w.sharp,effective[35])}else{None};
  if let Some(affinity)=affinity.filter(|_|(w.kind>=11||sharp.is_some())&&expanded.is_some()){
   let e=crate::set_efr::estimate(w.attack,affinity,sharp,effective);let mut text=Text::new();let _=write!(text,"Set raw {:.0}   Affinity {}%",e.raw,e.affinity);c.text(563.0,206.0,text.str(),TEXT,14.0);
   text=Text::new();let _=write!(text,"Raw EFR {:.1}",e.efr);c.text(563.0,230.0,text.str(),GOLD,16.0);
   text=Text::new();let _=write!(text,"Weak-point EFR {:.1}",e.weak_efr);c.text(563.0,252.0,text.str(),GOLD,16.0);
   let sustained=s.offense.and_then(|weapon|crate::set_offense::sustained(weapon,&s.totals.points));
   if w.kind<11{if let Some(avg)=sustained{text=Text::new();let _=write!(text,"Sustained index {:.1} - Weak-point {:.1}",avg.raw,avg.weak_raw);c.text(563.0,276.0,text.str(),0xff9ecfb6,12.0);}}
   let mut element_y=300.0;
   if let Some(base)=s.equipped_metrics{
    text=Text::new();let _=write!(text,"Equipped EFR {:.1} - Weak-point {:.1}",base.raw,base.weak_raw);c.text(563.0,element_y,text.str(),MUTED,12.0);element_y+=19.0;
    text=Text::new();if base.raw>0.0&&base.weak_raw>0.0{let _=write!(text,"Peak change {:+.1} ({:+.1}%) - Weak-point {:+.1} ({:+.1}%)",e.efr-base.raw,(e.efr/base.raw-1.0)*100.0,e.weak_efr-base.weak_raw,(e.weak_efr/base.weak_raw-1.0)*100.0);}else{let _=write!(text,"Peak change {:+.1} - Weak-point {:+.1}",e.efr-base.raw,e.weak_efr-base.weak_raw);}c.text(563.0,element_y,text.str(),if e.weak_efr>=base.weak_raw{0xff9ecfb6}else{0xff8888ee},12.0);element_y+=22.0;
   }

   if let(Some(avg),Some(base))=(sustained,s.equipped_average){if w.kind<11&&base.weak_raw>0.0{text=Text::new();let _=write!(text,"Equipped cycle {:.1} - Weak {:.1} ({:+.1}%)",base.raw,base.weak_raw,(avg.weak_raw/base.weak_raw-1.0)*100.0);c.text(563.0,element_y,text.str(),if avg.weak_raw>=base.weak_raw{0xff9ecfb6}else{0xff8888ee},12.0);element_y+=21.0;}}
   for &(key,value)in crate::weapon_data::WEAPONS[node].stats{let tree=match key{"Fire"=>27,"Water"=>28,"Thunder"=>29,"Ice"=>30,"Dragon"=>31,_=>continue};let Some(base)=value.parse::<u16>().ok().filter(|&v|v>0)else{continue;};
    let elem=crate::set_efr::element(base,tree,w.kind,sharp,e.affinity,e.weak_affinity,effective);if let Some(icon)=crate::ui_pixels::stat(key){c.sprite(icon,563.0,element_y-2.0,18.0);}text=Text::new();let _=write!(text,"{} {:.0} - Effective {:.1} - Weak-point {:.1}",key,elem.value,elem.effective,elem.weak_effective);c.text(587.0,element_y,text.str(),GOLD,13.0);element_y+=23.0;
   }

   if let Some(avg)=sustained.filter(|a|w.kind<11&&a.element>0.0){text=Text::new();let _=write!(text,"Cycle element index {:.1} - Weak-point {:.1}",avg.element,avg.weak_element);c.text(563.0,element_y,text.str(),0xff9ecfb6,12.0);element_y+=21.0;}
   text=Text::new();let _=write!(text,"{} - unbuffed - Affinity on weak points: {}%",sharp.map_or("Before ammo modifiers",|i|["Max red","Max orange","Max yellow","Max green","Max blue","Max white","Max purple"][i as usize]),e.weak_affinity);c.text(563.0,element_y,text.str(),MUTED,11.0);c.text(563.0,element_y+18.0,"Separate estimates; before attack modifiers / hitzones. No items or arts.",MUTED,10.0);
   let mut cycle_height=0.0;
   if let Some(cycle)=s.offense.and_then(|weapon|crate::set_offense::cycle(weapon,&s.totals.points)){text=Text::new();let _=write!(text,"Cycle model: ~{:.0} hits through {} - {:.0} hits/s - {:.0}s sharpening",cycle.hits,["red","orange","yellow","green","blue","white","purple"][cycle.through as usize],crate::set_offense::CONTACTS_PER_SECOND,cycle.sharpen_seconds);c.text(563.0,element_y+36.0,text.str(),MUTED,10.0);cycle_height=18.0;}
   stats_y=element_y+61.0+cycle_height;
  }else{c.paragraph(563.0,206.0,370.0,if expanded.is_none(){"EFR unavailable: this skill interaction is unverified."}else{"EFR unavailable: weapon affinity or sharpness is unknown."},MUTED,12.0,0,2);stats_y=if w.kind<11&&expanded.is_some(){334.0}else{266.0};}
 }else{c.text(563.0,206.0,"EFR needs a matching equipped weapon, not a generic profile.",MUTED,12.0);stats_y=254.0;}
 c.line(561.0,stats_y-29.0,1232.0,stats_y-29.0,EDGE);c.text(563.0,stats_y-22.0,"Skills",GOLD,12.0);
 let start=s.skill_row/builder::POINTS_PAGE*builder::POINTS_PAGE;let mut y=stats_y;c.clip(555.0,stats_y-3.0,679.0,603.0-stats_y);
 for(i,&tree)in s.skill_rows[..s.skill_count].iter().enumerate().skip(start).take(builder::POINTS_PAGE){let points=s.totals.points[tree as usize];let active=builder::activation(tree,points);let torso=tree==data::TORSO_UP&&points>0;let enabled=active.is_some()||torso;let height=if enabled{26.0}else{20.0};let focused=s.skills&&i==s.skill_row;if c.hovered(555.0,y,679.0,if focused&&enabled{60.0}else{height})&&!focused{c.action.set(Action::BuilderFocus(i));}
  let threshold=active.map(|id|data::ACTIVATIONS[id].points).or_else(||if points<0{data::ACTIVATIONS.iter().filter(|a|a.tree==tree&&a.points<0).map(|a|a.points).max()}else{data::ACTIVATIONS.iter().filter(|a|a.tree==tree&&a.points>0).map(|a|a.points).min()});let mut line=Text::new();if torso{let _=write!(line,"Torso Up - chest skill copy");}else if let Some(threshold)=threshold{let _=write!(line,"{}  {} / {}",if active.is_some(){builder::skill_name(tree)}else{data::TREE_NAMES[tree as usize]},points,threshold);}else{let _=write!(line,"{} {:+}",data::TREE_NAMES[tree as usize],points);}
  if focused{c.rect(555.0,y-3.0,679.0,height,0xff274653);}c.text(563.0,y,line.str(),if !enabled{0xff929292}else if points<0{0xff8888ee}else{TEXT},if enabled{16.0}else{12.0});
  if let Some(id)=active{c.hit(555.0,y,679.0,26.0,Action::BuilderEffect(id));if let Some(effect)=brief_effect(id){let x=563.0+crate::game_ui::width(16.0,line.str())+18.0;c.text(x,y+3.0,effect,MUTED,11.0);}}y+=height;
  if focused&&enabled{if let Some(id)=active{y=skill_details(c,id,y);}else if torso{c.paragraph(563.0,y,657.0,"Copies the chest's skill points, including its decorations, once per Torso Up piece.",MUTED,11.0,0,2);y+=34.0;}}
 }
 c.endclip();
 if s.skill_count>builder::POINTS_PAGE{button(c,1012.0,610.0,102.0,"Previous",14,0,false);button(c,1124.0,610.0,102.0,"Next",14,1,false);}
 let mut summary=Text::new();let _=write!(summary,"Base defense {}   Sockets {} / {} used   {} armor pieces missing",defense,used.iter().map(|&v|u32::from(v)).sum::<u32>(),capacity.iter().map(|&v|u32::from(v)).sum::<u32>(),missing);c.text(33.0,665.0,summary.str(),MUTED,14.0);
 if bench::state().nav.screen==Screen::SavedDetail{button(c,30.0,694.0,177.0,"Rename",7,bench::state().selected_saved,false);button(c,220.0,694.0,177.0,"Search to revalidate",13,0,false);}else{action_button(c,30.0,694.0,367.0,"Save build",5,0,8);}
 let pending=builder::pending_wishes();let suggested=builder::result_weapon_node().is_some_and(|n|Some(n)!=builder::actual_weapon_node());let mut wish=Text::new();if pending>0{let _=write!(wish,"Wishlist {} equipment",pending);}else if missing>0||suggested{let _=write!(wish,"Equipment already wishlisted");}else{let _=write!(wish,"All armor owned");}action_button(c,410.0,694.0,360.0,wish.str(),19,0,9);action_button(c,810.0,694.0,433.0,"Pause / continue search",18,0,0);
 let mut report=Text::new();if let Some((added,listed,owned,failed))=s.wish_report{let _=write!(report,"{}: {} added, {} already listed, {} owned.",if failed{"Wishlist save failed"}else{"Wishlist"},added,listed,owned);}
 c.text(33.0,734.0,if !report.str().is_empty(){report.str()}else if !bench::state().notice.is_empty(){bench::state().notice}else if bench::state().saved_context{"Saved loadout: run search to revalidate availability."}else if crate::set_unlock::planning(){"Planning override: recipe and quest unlock flags are unverified."}else if builder::unverified(){"Some equipment availability is unverified."}else{"Native progression availability verified."},GOLD,12.0);
}

fn setting_row(c:&Canvas,y:f32,label:&str,value:&str,row:usize,selected:bool,dropdown:bool){
 c.card(32.0,y,1212.0,68.0,selected);c.text(55.0,y+22.0,label,TEXT,21.0);c.text(585.0,y+23.0,value,GOLD,20.0);
 if selected{prompt(c,3,1144.0,y+21.0);}
 if dropdown{c.line(1192.0,y+29.0,1203.0,y+39.0,GOLD);c.line(1203.0,y+39.0,1214.0,y+29.0,GOLD);}
 c.hit(32.0,y,1212.0,68.0,Action::Workbench(23,row));
}
fn settings(c:&Canvas){
 let s=bench::state();let prefs=saved::preferences();let mut rows=[0;206];
 if let Some(field)=s.nav.dropdown{
  c.text(35.0,175.0,match field{0=>"Village progression",1=>"Hub progression",3=>"Weapon sockets",5=>"Weapon target",_=>"Assign skill priority"},CYAN,25.0);
  c.text(35.0,213.0,"Choose an option. Back cancels without changing it.",MUTED,16.0);
  for i in 0..bench::dropdown_count(field){let x=35.0+(i/7)as f32*610.0;let y=258.0+(i%7)as f32*60.0;let mut name=Text::new();
   if field==5{let _=write!(name,"{}",bench::WEAPON_TARGETS[i].1);}
   else if i==0{let _=write!(name,"{}",if field==4{"Default priority"}else{"Automatic"});}
   else if field==4{let _=write!(name,"Priority {}",i);}
   else if field==3{let _=write!(name,"{} sockets",i-1);}
   else if field==1&&i>=9{let _=write!(name,"G {} stars",i-8);}
   else{let _=write!(name,"{} stars",i-1);}
   c.card(x,y,590.0,50.0,i==s.choice);let icon=if field==5{crate::ui_pixels::stat(bench::WEAPON_TARGETS[i].1)}else{None};if let Some(icon)=icon{c.sprite(icon,x+18.0,y+12.0,26.0);}c.text(x+if icon.is_some(){56.0}else{20.0},y+13.0,name.str(),TEXT,21.0);if i==s.choice{prompt(c,3,x+540.0,y+13.0);}c.hit(x,y,590.0,50.0,Action::Workbench(22,i));
  }
 }else if let Some(group)=s.nav.group{
  let priority=prefs.order.iter().position(|&g|g==group).unwrap_or(0)+1;let mut title=Text::new();let _=write!(title,"Priority {}",priority);c.text(35.0,174.0,title.str(),CYAN,25.0);
  c.text(35.0,211.0,"Select a skill to move it to another priority.",MUTED,17.0);
  let n=bench::group_skills(group,&mut rows);let start=s.row/6*6;
  for(i,&tree)in rows[..n].iter().enumerate().skip(start).take(6){let y=256.0+(i-start)as f32*70.0;c.card(32.0,y,1212.0,62.0,i==s.row);let mut label=Text::new();let _=write!(label,"{}. {}",i+1,data::TREE_NAMES[tree as usize]);c.text(52.0,y+20.0,label.str(),TEXT,21.0);c.hit(32.0,y,730.0,62.0,Action::Workbench(25,i));if i==s.row{action_button(c,850.0,y+14.0,365.0,"Move to priority...",25,i,3);}else{button(c,850.0,y+14.0,365.0,"Move to priority...",25,i,false);}}
 }else if s.nav.priorities{
  c.text(35.0,174.0,"Skill Priorities",CYAN,25.0);c.text(35.0,214.0,"Priority 1 is highest. Open a list to move individual skills between priorities.",MUTED,17.0);
  for(i,&group)in prefs.order.iter().enumerate(){let y=263.0+i as f32*106.0;let n=bench::group_skills(group,&mut rows);c.card(32.0,y,1212.0,92.0,i==s.row);let mut name=Text::new();let _=write!(name,"Priority {}",i+1);c.text(53.0,y+14.0,name.str(),GOLD,23.0);let mut preview=Text::new();for &tree in rows[..n.min(5)].iter(){if !preview.str().is_empty(){let _=write!(preview,", ");}let _=write!(preview,"{}",data::TREE_NAMES[tree as usize]);}c.paragraph(54.0,y+49.0,960.0,preview.str(),MUTED,16.0,0,1);let mut count=Text::new();let _=write!(count,"{} skills",n);c.text(1090.0,y+19.0,count.str(),MUTED,17.0);if i==s.row{prompt(c,3,1195.0,y+14.0);}c.hit(32.0,y,1212.0,92.0,Action::Workbench(23,i));}
 }else if s.nav.requirements{
  c.text(35.0,174.0,"Requirements",CYAN,25.0);c.text(35.0,215.0,"Automatic follows your character. Overrides change the search, not your save.",MUTED,17.0);
  for row in 0..4{let mut value=Text::new();match row{0=>{if prefs.village==255{let _=write!(value,"Automatic");}else{let _=write!(value,"{} stars",prefs.village);}},1=>{if prefs.hub==255{let _=write!(value,"Automatic");}else if prefs.hub>=8{let _=write!(value,"G {} stars",prefs.hub-7);}else{let _=write!(value,"{} stars",prefs.hub);}},2=>{},_=>{if s.slots_override<0{let _=write!(value,"Automatic ({} sockets)",bench::slots());}else{let _=write!(value,"{} sockets",bench::slots());}}}
   let y=265.0+row as f32*89.0;setting_row(c,y,["Village stars","Hub stars","Owned armor only","Weapon slots"][row],value.str(),row,row==s.row,row!=2);
   if row==2{c.frame(1,1180.0,y+18.0,34.0,34.0,if prefs.owned_only{GOLD}else{EDGE});if prefs.owned_only{c.line(1187.0,y+34.0,1195.0,y+43.0,GOLD);c.line(1195.0,y+43.0,1209.0,y+25.0,GOLD);}}
  }
  c.paragraph(40.0,650.0,1170.0,"Star overrides are for planning: special quest and recipe unlocks still need checking. Set both star fields to Automatic to use your character's current unlocks throughout.",MUTED,15.0,0,3);
 }else{
  c.text(35.0,174.0,"Set Builder settings",CYAN,25.0);
  setting_row(c,257.0,"Requirements","Progression, ownership and sockets",0,s.row==0,true);
  setting_row(c,360.0,"Skill Priorities","Edit Priority 1, 2, 3 and 4",1,s.row==1,true);
  c.card(32.0,539.0,1212.0,68.0,s.row==2);c.text(55.0,560.0,"Reset Set Builder Settings",TEXT,22.0);c.hit(32.0,539.0,1212.0,68.0,Action::Workbench(26,0));c.text(42.0,633.0,"Resets search settings and skill priorities. Saved builds are kept.",MUTED,17.0);
 }
 c.text(35.0,729.0,if saved::failed(){"Could not save settings. Previous data retained."}else{s.notice},GOLD,13.0);
}

fn saved(c:&Canvas){let s=bench::state();c.text(32.0,171.0,"Saved builds",CYAN,23.0);if saved::entries().is_empty(){c.text(35.0,235.0,"Save a build from the results screen to keep its complete loadout.",MUTED,18.0);return;}let start=s.row/6*6;
 for(i,b)in saved::entries().iter().enumerate().skip(start).take(6){let y=218.0+(i-start)as f32*73.0;c.card(30.0,y,1214.0,64.0,i==s.row);c.clip(43.0,y+5.0,690.0,54.0);c.text(47.0,y+9.0,b.name(),TEXT,19.0);let mut line=Text::new();let _=write!(line,"{} / {} weapon slots / {} jewel placements",bench::WEAPONS[b.weapon[0]as usize],b.weapon[3],b.jewel_count);c.text(47.0,y+36.0,line.str(),MUTED,13.0);c.endclip();c.hit(30.0,y,715.0,64.0,Action::Workbench(6,i));if i==s.row{action_button(c,758.0,y+15.0,143.0,"Open",6,i,3);action_button(c,912.0,y+15.0,143.0,"Rename",7,i,0);action_button(c,1066.0,y+15.0,160.0,"Delete",8,i,9);}else{button(c,758.0,y+15.0,143.0,"Open",6,i,false);button(c,912.0,y+15.0,143.0,"Rename",7,i,false);button(c,1066.0,y+15.0,160.0,"Delete",8,i,false);}}
 c.paragraph(35.0,692.0,1195.0,"Loadouts retain stable equipment IDs. Opening checks armor type, charm ownership and socket capacity. Run a fresh search to revalidate current unlocks.",MUTED,14.0,0,2);c.text(35.0,734.0,s.notice,GOLD,12.0);
}

fn name_editor(c:&Canvas,u:&Ui){c.text(35.0,170.0,"Rename saved build",CYAN,24.0);let mut name=Text::new();let cursor=u.editor.cursor.min(u.len);let _=write!(name,"{}|{}",core::str::from_utf8(&u.query[..cursor]).unwrap_or(""),core::str::from_utf8(&u.query[cursor..u.len]).unwrap_or(""));c.card(40.0,216.0,1190.0,45.0,true);c.text(55.0,227.0,name.str(),TEXT,21.0);c.hit(40.0,216.0,1190.0,45.0,Action::Search);
 if u.typing{for(i,k)in crate::search::KEYS.iter().enumerate(){let(col,row)=crate::search::position(i);let x=100.0+col as f32*106.0;let y=292.0+row as f32*57.0;let w=if row==4{190.0}else{94.0};c.card(x,y,w,47.0,i==u.key);c.text(x+13.0,y+11.0,k,TEXT,22.0);c.hit(x,y,w,47.0,Action::SearchKey(i));}}
 action_button(c,40.0,658.0,275.0,"Save name",9,0,3);action_button(c,331.0,658.0,275.0,"Controller keyboard",16,0,1);action_button(c,622.0,658.0,275.0,"Cancel",10,0,2);c.text(43.0,719.0,bench::state().notice,MUTED,14.0);
}
fn effect(c:&Canvas,id:usize){let mut buf=[0;4096];c.text(34.0,174.0,data::ACTIVATIONS[id].name,CYAN,24.0);let n=c.paragraph(35.0,229.0,1190.0,skill_effect(id,&mut buf),TEXT,19.0,builder::state().effect_line,builder::EFFECT_PAGE);builder::effect_lines(n);}

fn comparison(c:&Canvas){let Some(first)=bench::state().compare.as_ref()else{return;};let Some(second)=builder::saved_build()else{return;};c.text(33.0,170.0,"Compare complete loadouts",CYAN,24.0);
 for(col,b)in[first,&second].iter().enumerate(){let x=32.0+col as f32*615.0;c.card(x,212.0,596.0,455.0,false);c.text(x+15.0,225.0,if col==0{"Pinned build"}else{"Current result"},GOLD,20.0);for slot in 0..5{let name=crate::armor_data::ARMOR.iter().find(|a|a.key==b.armor[slot]).map_or("Missing catalog entry",|a|a.name);c.text(x+15.0,270.0+slot as f32*35.0,name,TEXT,16.0);}let mut points=Text::new();if let Some(totals)=builder::saved_totals(b){for tree in 1..206{if let Some(id)=builder::activation(tree as u8,totals.points[tree]){if !points.str().is_empty(){let _=write!(points," / ");}let _=write!(points,"{}",data::ACTIVATIONS[id].name);}}}c.paragraph(x+15.0,462.0,565.0,points.str(),GOLD,16.0,0,4);let mut jewels=Text::new();let _=write!(jewels,"{} jewels / {} weapon slots",b.jewel_count,b.weapon[3]);c.text(x+15.0,615.0,jewels.str(),MUTED,15.0);}
 button(c,35.0,691.0,260.0,"Clear comparison",12,0,false);button(c,310.0,691.0,260.0,"Back to result",10,0,false);
}
