"""Exercise production joint seeds with actual owned armor/charm skill facts.

No live game/save dependency. Verifies frontier-index rebasing and rejecting
an otherwise identical weapon when its sockets cannot hold the seed jewels.
"""
import os,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'tools/native_preview'))
import host_build

def main():
 snapshot=dict(weapon_kind=3,weapon_native=2,weapon_level=4,gender=0,hr=4,
  owned=[dict(box_index=i,slot=slot,native=native)for i,(slot,native)in enumerate([(0,611),(0,446),(1,264),(2,351),(3,446),(4,298)])],
  charms=[dict(box_index=0,slots=0,trees=[0,0],points=[0,0]),dict(box_index=1,slots=1,trees=[74,18],points=[2,2]),dict(box_index=2,slots=0,trees=[0,0],points=[0,0]),dict(box_index=620,slots=3,trees=[71,148],points=[5,1])],equipped=[bytes(44)for _ in range(7)])
 profile=ROOT/'build/native-joint-owned-combo';profile.mkdir(exist_ok=True)
 host_build.prepare(snapshot,profile);out=profile/'native';builder=out/'set_builder.rs'
 builder.write_text(builder.read_text()+r'''
pub fn verify_joint_owned_combo(){
 let mut s=State::new();s.joint=true;s.joint_target=255;s.joint_count=2;s.joint_first=2;s.joint_ready=true;
 let high=crate::world::TREE.iter().position(|w|w.name=="Hidden Stinger"&&w.level==4).unwrap();
 let low=crate::world::TREE.iter().enumerate().find(|&(i,w)|w.kind==6&&crate::set_weapons::context(i).is_some_and(|c|c.slots==0)).unwrap().0;
 s.joint_nodes[0]=high as u16;s.joint_nodes[1]=low as u16;
 for(slot,natives)in [(0,&[446,611][..]),(1,&[264][..]),(2,&[351][..]),(3,&[446][..]),(4,&[298][..])]{
  for &native in natives{let id=armor::ARMOR.iter().position(|a|a.slot as usize==slot&&a.native==native).unwrap();let at=s.armor_count[slot]as usize;s.armor_ids[slot][at]=id as u16;s.armor_count[slot]+=1;}
 }
 prepare_charms(&mut s);assert!(!s.charm_ids[..s.charm_count].iter().enumerate().all(|(i,&id)|i==id as usize),"fixture needs nonidentity physical charm mapping");
 for native in [2669,2763,2765]{let id=data::DECO.iter().position(|d|d.native==native).unwrap();s.jewel_ids[s.jewel_count]=id as u16;s.jewel_count+=1;}
 assert!(apply_weapon(&mut s,high));
 for _ in 0..20000{joint_slice(&mut s);if s.joint_seed.task>0{break;}}
 assert!(s.joint_seed.task>0,"first target did not complete");
 let r=s.results[..s.count].iter().flatten().find(|r|{let p=evaluate(&s,r).points;p[18]>=20&&p[70]>=20&&p[71]>=10}).expect("joint armor/charm/jewel seed missing");
 assert_eq!(r.charm,4,"frontier charm was not rebased to its physical snapshot index");
 let at=s.results[..s.count].iter().position(|v|v.as_ref()==Some(r)).unwrap();assert_eq!(s.result_weapons[at],high as u16);
 assert!(s.result_weapons[..s.count].iter().all(|&node|node!=low as u16),"10-socket seed published on zero-socket weapon");
 assert!(apply_weapon(&mut s,high));let r=s.results[at].unwrap();let(c,u)=slots_for(&s,&r);assert!((0..7).all(|i|u[i]<=c[i]));
 let m=crate::set_offense::sustained(s.offense.unwrap(),&evaluate(&s,&r).points).unwrap();assert!((m.weak_raw-(10.0*313.5+70.0*285.0)/88.0).abs()<0.005);
 println!("PASS: owned combo crosses all three thresholds; physical charm mapping and per-weapon capacity verified");
}
''')
 main=out/'main.rs';main.write_text(main.read_text().replace('fn main(){','fn preview_main(){',1)+'\nfn main(){set_player::init();set_builder::verify_joint_owned_combo();}\n')
 subprocess.run(['/usr/bin/rustc','--edition=2024','--cfg','feature="host-preview"','-C','opt-level=2','-A','warnings',str(main),'-o',str(out/'regression')],cwd=ROOT,check=True,env={**os.environ,'RUSTUP_HOME':str(Path.home()/'Projects/mhgu-forge-work/toolchain/rustup')})
 subprocess.run([str(out/'regression')],cwd=ROOT,check=True)
if __name__=='__main__':main()
