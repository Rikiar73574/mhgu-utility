"""Check final published charm selection with real armor and skill tables."""
import os, subprocess, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools/native_preview'))
import host_build

def main():
 snapshot = dict(weapon_kind=6, weapon_native=2, weapon_level=4, gender=0, hr=4,
  owned=[], charms=[dict(box_index=0, slots=1, trees=[71,121], points=[2,-10]),
  dict(box_index=620, slots=3, trees=[71,148], points=[5,1])], equipped=[bytes(44) for _ in range(7)])
 profile=ROOT/'build/native-charm-upgrade'; profile.mkdir(exist_ok=True)
 host_build.prepare(snapshot,profile); out=profile/'native'; builder=out/'set_builder.rs'
 builder.write_text(builder.read_text()+r'''
pub fn verify_charm_upgrade(){
 let mut s=State::new();
 for(slot,native)in [(0,446),(1,264),(2,351),(3,446),(4,298)]{
  let id=armor::ARMOR.iter().position(|a|a.slot as usize==slot&&a.native==native).unwrap();
  s.armor_ids[slot][0]=id as u16;s.armor_count[slot]=1;
 }
 prepare_charms(&mut s);
 let mut r=solver::Solution{armor:[0;5],charm:0,jewels:[solver::Placement::default();solver::MAX_JEWELS],jewel_count:0,totals:[0;6]};r.charm=1;
 let initial=evaluate(&s,&r);assert_eq!(initial.points[121],-10);
 let score=rank(&s,&r);retain(&mut s,r,score);
 let best=s.results[0].unwrap();assert_eq!(best.charm,2,"published result must replace dominated Hunger charm with owned three-slot Tenderizer +5");
 let all=evaluate(&s,&best);assert_eq!(all.points[121],0);assert_eq!(all.points[71],initial.points[71]+3);
 assert_eq!(slots_for(&s,&best).0[5],3);
 let hunger=data::ACTIVATIONS.iter().position(|a|a.tree==121&&a.points==-10).unwrap();
 s.goals[0]=hunger;s.goal_count=1;s.count=0;s.results.fill(None);
 retain(&mut s,r,score);assert_eq!(s.results[0].unwrap().charm,1,"explicit negative requirement must remain satisfied");
 println!("PASS: published fallback result upgrades owned charm; explicit negative goal remains valid");
}
''')
 main=out/'main.rs';main.write_text(main.read_text().replace('fn main(){','fn preview_main(){',1)+'\nfn main(){set_player::init();set_builder::verify_charm_upgrade();}\n')
 subprocess.run(['/usr/bin/rustc','--edition=2024','--cfg','feature="host-preview"','-C','opt-level=2','-A','warnings',str(main),'-o',str(out/'regression')],cwd=ROOT,check=True,env={**os.environ,'RUSTUP_HOME':str(Path.home()/'Projects/mhgu-forge-work/toolchain/rustup')})
 subprocess.run([str(out/'regression')],cwd=ROOT,check=True)

if __name__=='__main__':main()
