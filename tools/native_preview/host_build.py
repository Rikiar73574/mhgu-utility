"""Compile shared production optimizer and Set Builder view for the local CPU.
Only platform adapters (drawing, save snapshot and private storage) differ.
"""
from pathlib import Path
import ast,hashlib,json,os,re,subprocess
ROOT=Path(__file__).resolve().parents[2]
def shared_sources():
 modules=['set_weapons','ui_font','set_equipped','set_solver','set_focus','set_skills','set_efr','set_offense','set_workbench','set_saved','editor','skill_text','hint_tokens','search','ui_art']
 return '\n'.join(f'#[path={json.dumps(str(ROOT/"mod/src"/(name+".rs")))}] mod {name};' for name in modules)+f'\nmod set_builder;\nmod view; // set_builder_view is included directly by view\n'
def prepare(snapshot,profile):
 src=ROOT/'mod/src';out=profile/'native';out.mkdir(exist_ok=True)
 data=(ROOT/'build/generated/weapon_data.rs').read_text()
 mapping=ast.literal_eval('['+re.search(r'pub static GAME_WEAPONS:[^=]+=&\[(.*?)\];',data,re.S)[1]+']')
 key=(snapshot['weapon_kind'],snapshot['weapon_native'],snapshot['weapon_level'])
 node=next(v for a,b,c,v in mapping if (a,b,c)==key)
 rows=re.findall(r'^Weapon\{.*$',data,re.M);stats=rows[node]
 snapshot['weapon_slots']=int(re.search(r'\("Slots","([0-3])"\)',stats)[1])
 # Platform selection only: production ARM and native browser share all behavior.
 builder=(src/'set_builder.rs').read_text().replace('#[cfg(target_arch="arm")]','#[cfg(any(target_arch="arm",feature="host-preview"))]').replace('#[cfg(not(target_arch="arm"))]','#[cfg(not(any(target_arch="arm",feature="host-preview")))]')
 builder=builder.replace('#[cfg(any(target_arch="arm",feature="host-preview"))]unsafe{','#[cfg(target_arch="arm")]unsafe{')
 builder=builder.replace('crate::set_equipped::current(w,s.weapon_slots)','crate::set_player::equipped_records().and_then(|r|crate::set_equipped::points(&r,s.weapon_slots)).and_then(|p|crate::set_offense::metrics(w,&p))')
 (out/'set_builder.rs').write_text(builder)
 lib=(src/'lib.rs').read_text();types=lib[lib.index('struct Local<'):lib.index('#[unsafe(no_mangle)]pub extern "C" fn forge_onLoad')]
 # The shared Canvas is compiled unchanged; the browser records its draw calls.
 view=(src/'view.rs').read_text();canvas=view[view.index('use super::{Ui,Text,catalog,world};'):view.index('pub(super) fn draw(u:&mut Ui)')]
 tail=view[view.index('fn skill_effect('):view.index('fn armor_set_overview(')]
 (out/'view.rs').write_text(f'#[path={json.dumps(str(src/"set_builder_view.rs"))}]mod workbench;\n'+canvas+view[view.index('fn keyboard('):view.index('fn items(')]+tail+'''\npub fn render(u:&mut Ui,point:Option<(f32,f32)>){let c=Canvas{desktop:u.desktop,d:imgui::DrawList::foreground(),f:core::ptr::null_mut(),s:1.6,x:0.0,y:0.0,click:point,action:Cell::new(Action::None)};workbench::draw(&c,u);}\n''')
 game=(src/'game_ui.rs').read_text();game='use forge::{imgui,sys::imgui::ImVec2};use super::game_ui_data as data;\n'+game[game.index('fn tint('):]
 game+='\npub fn font()->*mut forge::sys::imgui::ImFont{core::ptr::null_mut()}\npub fn text(_: &imgui::DrawList,_:*mut forge::sys::imgui::ImFont,size:f32,p:ImVec2,c:u32,t:&str){crate::record_text(p.x,p.y-size*crate::ui_font::TOP,size*crate::ui_font::SCALE*2048.0/2789.0,c,t);}\n'
 game+='\nfn heading_text(_: &imgui::DrawList,size:f32,p:ImVec2,t:&str){crate::record_text(p.x,p.y-size*crate::ui_font::heading::TOP,size*crate::ui_font::heading::SCALE*1000.0/1362.0,0xff8fc8e3,t); }\n'
 game+='\npub fn width(size:f32,text:&str)->f32{english_width(size,text)}\npub fn heading_width(size:f32,text:&str)->f32{english_heading_width(size,text)}\n'
 (out/'game_ui.rs').write_text(game)
 player=(src/'set_player.rs').read_text().split('/// Reads may fail;')[0]
 player+='\nstatic mut DATA:Snapshot=Snapshot::new();pub fn snapshot()->&\'static Snapshot{unsafe{&*(&raw const DATA)}}pub fn refresh()->bool{true}pub fn equipped_weapon_node(_:&Snapshot)->Option<usize>{Some('+str(node)+')}\npub fn init(){unsafe{let s=&mut*(&raw mut DATA);s.status=Status::Ready;'
 native_types=ast.literal_eval(re.search(r'const NATIVE_WEAPON_TYPES:[^=]+=(\[[^;]+\]);',(src/'set_player.rs').read_text())[1]);kind=native_types[snapshot['weapon_kind']]
 player+=f's.gender=Some({snapshot["gender"]});s.hunter=Some({int(kind>=11)});s.weapon_type=Some({kind});s.weapon_slots=Some({snapshot["weapon_slots"]});s.hr=Some({snapshot["hr"]});s.capacity=2000;'
 element=next((str(t) for name,t in [('Fire',27),('Water',28),('Thunder',29),('Ice',30),('Dragon',31)] if f'("{name}",' in stats),'0')
 status=next((str(t) for name,t in [('Poison',1),('Paralysis',2),('Sleep',3),('Blastblight',92)] if f'("{name}",' in stats),'0')
 player+=f's.element=Some({element});s.status_element=Some({status});s.owned_count={len(snapshot["owned"])};s.charm_count={len(snapshot["charms"])};'
 for i,a in enumerate(snapshot['owned']):player+=f's.owned[{i}]=OwnedArmor{{slot:{a["slot"]},native:{a["native"]}}};'
 for i,c in enumerate(snapshot['charms']):
  player+=f's.charms[{i}]=Charm{{box_index:{c["box_index"]},slots:{c["slots"]},skills:['+','.join(f'Skill{{tree:{t},points:{p}}}'for t,p in zip(c['trees'],c['points']))+']};'
 player+='}}\n';player+='pub fn equipped_records()->Option<[[u8;44];7]>{Some(['+','.join('['+','.join(map(str,r))+']'for r in snapshot['equipped'])+'])}\n';original=(src/'set_player.rs').read_text();player+=original[original.index('pub fn box_location('):]
 (out/'set_player.rs').write_text(player)
 unlock=(src/'set_unlock.rs').read_text();rank=unlock[unlock.index('pub fn armor_rank_allowed'):unlock.index('#[cfg(all(not(test),not(feature="ui-preview")))]mod live')]
 (out/'set_unlock.rs').write_text(rank+(src/'set_preview_unlock.rs').read_text().replace('//!','//').replace('super::armor_rank_allowed','armor_rank_allowed'))
 with (out/'set_unlock.rs').open('a')as f:f.write('\npub fn weapon_material(_:u16)->Option<bool>{None}\n')
 quest=(src/'quest.rs').read_text();(out/'quest.rs').write_text(quest[:quest.index('#[cfg(not(test))]mod live')]);
 generated=['quest_data','armor_data','set_data','catalog','world','weapon_data','ui_pixels','game_ui']
 mods='\n'.join(f'mod {"game_ui_data" if n=="game_ui" else n}{{include!({json.dumps(str(ROOT/"build/generated"/(n+".rs")))});}}'for n in generated)
 setup=shared_sources()+mods+'\nmod quest;mod game_ui;mod set_player;mod set_unlock;\n'+types
 harness=(ROOT/'tools/native_preview/host.rs').read_text().replace('// SHARED_MODULES',setup)
 (out/'main.rs').write_text(harness)
 rustc=Path('/usr/bin/rustc')
 result=subprocess.run([str(rustc),'--edition=2024','--cfg','feature="host-preview"','-C','opt-level=2','-A','warnings',str(out/'main.rs'),'-o',str(out/'preview')],cwd=ROOT,capture_output=True,text=True,env={**os.environ,'RUSTUP_HOME':str(Path.home()/'Projects/mhgu-forge-work/toolchain/rustup')})
 (out/'build.log').write_text(result.stderr)
 if result.returncode:raise RuntimeError('Native preview compilation failed: '+result.stderr[:12000])
 return out/'preview'
