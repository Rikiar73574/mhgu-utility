"""Exercise production ARM joint scheduler on host with real generated catalogs.

Only platform cfgs and snapshot/UI adapters differ, as in native_preview.
No save file or running game is used. Fixture equipment is deliberately non-offensive
so the late charm's extra sockets are the only route to its winning skills.
"""
import argparse,ast,json,os,re,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'tools/native_preview'))
import host_build

def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--expert-points',type=int,choices=(7,9),default=7);args=parser.parse_args()
 data=(ROOT/'build/generated/weapon_data.rs').read_text()
 mapping=ast.literal_eval('['+re.search(r'pub static GAME_WEAPONS:[^=]+=&\[(.*?)\];',data,re.S)[1]+']')
 kind,native,level,node=next(r for r in mapping if r[0]==6)
 charms=[dict(box_index=i,slots=0,trees=[0,0],points=[0,0])for i in range(90)]
 charms[2]=dict(box_index=2,slots=0,trees=[18,0],points=[10,0])
 for n in range(31):charms[4+2*n]=dict(box_index=4+2*n,slots=0,trees=[81+n,0],points=[1,0])
 charms[66]=dict(box_index=66,slots=3,trees=[18,70],points=[9,args.expert_points])
 snapshot=dict(weapon_kind=kind,weapon_native=native,weapon_level=level,gender=0,hr=4,owned=[],charms=charms,equipped=[bytes(44)for _ in range(7)])
 profile=ROOT/'build/native-joint-charm-seeds';profile.mkdir(exist_ok=True)
 host_build.prepare(snapshot,profile);out=profile/'native'
 builder=out/'set_builder.rs'
 builder.write_text(builder.read_text()+r'''

pub fn verify_joint_charm_seed_fixture(){
 let mut s=State::new();s.joint=true;s.joint_target=255;s.joint_count=1;s.joint_ready=true;s.joint_seed.done=true;
 let node=player::equipped_weapon_node(player::snapshot()).unwrap();s.joint_nodes[0]=node as u16;
 assert!(apply_weapon(&mut s,node));assert_eq!(s.weapon_slots,0,"fixture must not borrow weapon slots");
 s.focus_task=s.focus_count+2;
 for slot in 0..5{
  let id=armor::ARMOR.iter().position(|a|usize::from(a.slot)==slot&&a.slots==0&&a.hunter!=1&&armor::SKILLS[a.skill as usize..a.skill as usize+a.skill_count as usize].iter().all(|&(t,_)|matches!(data::ARMOR_TREES[t as usize],19..=26|81..=87|103..=137))).expect("non-offensive armor fixture");
  s.armor_ids[slot][0]=id as u16;s.armor_count[slot]=1;
 }
 prepare_charms(&mut s);
 assert_eq!(s.charm_count,33);assert_eq!(s.charm_ids[0],2);assert_eq!(s.charm_ids[32],66,"winning charm must require a second 32-record slice");
 let find_jewel=|tree,points,slots|data::DECO.iter().position(|d|d.slots==slots&&data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize].contains(&(tree,points))).unwrap()as u16;
 s.jewel_ids[0]=find_jewel(18,1,1);s.jewel_ids[1]=find_jewel(70,EXPERT_JEWEL_POINTS,EXPERT_JEWEL_SLOTS);s.jewel_count=2;
 let mut base=joint_candidate(&s,JointTrack::new());base.charm=3;
 let base_key=bonus_score(&s,&mut base).unwrap();
 let mut late=base;late.charm=67;
 assert!(base_key<bonus_score(&s,&mut late).unwrap(),"early zero-slot charm must win before jewels");
 let mut decorated=late;decorated.jewel_count=2;decorated.jewels[0]=solver::Placement{jewel:0,gear:5};decorated.jewels[1]=solver::Placement{jewel:1,gear:5};
 assert!(bonus_score(&s,&mut decorated).unwrap()<base_key,"late charm with actual jewels must beat base winner");
 let mut saw_base=false;let mut found=false;
 for _ in 0..1000{
  joint_slice(&mut s);
  saw_base|=s.results[..s.count].iter().flatten().any(|r|r.charm==3);
  if s.results[..s.count].iter().flatten().any(|r|r.charm==67&&{let t=evaluate(&s,r);t.points[18]>=10&&t.points[70]>=10}){found=true;break;}
 }
 assert!(saw_base,"early charm wasn't evaluated");
 assert!(found,"joint scheduler lost the late socket tradeoff before jewel refinement");
 let r=s.results[..s.count].iter().flatten().find(|r|r.charm==67&&evaluate(&s,r).points[70]>=10).unwrap();
 assert!(rank(&s,r)<rank(&s,&base));let(c,u)=slots_for(&s,r);assert!((0..7).all(|i|u[i]<=c[i]));
 println!("PASS: late physical charm67 + Attack1/Expert1 jewels beats early physical charm3; real frontier33, two charm slices");
}
'''.replace('EXPERT_JEWEL_POINTS','3'if args.expert_points==7 else'1').replace('EXPERT_JEWEL_SLOTS','2'if args.expert_points==7 else'1').replace('Attack1/Expert1','Attack1/Expert2'if args.expert_points==7 else'Attack1/Expert1'))
 main=out/'main.rs';main.write_text(main.read_text().replace('fn main(){','fn preview_main(){',1)+'\nfn main(){set_player::init();set_builder::verify_joint_charm_seed_fixture();}\n')
 command=['/usr/bin/rustc','--edition=2024','--cfg','feature="host-preview"','-C','opt-level=2','-A','warnings',str(main),'-o',str(out/'regression')]
 subprocess.run(command,cwd=ROOT,check=True,env={**os.environ,'RUSTUP_HOME':str(Path.home()/'Projects/mhgu-forge-work/toolchain/rustup')})
 subprocess.run([str(out/'regression')],cwd=ROOT,check=True)
if __name__=='__main__':main()
