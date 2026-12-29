"""Focused ARM regression for a real mixed harvest appraisal and compact anchor."""
import ast,struct
from pathlib import Path
source=Path(__file__).with_name('arm_smoke.py');nodes=[]
for node in ast.parse(source.read_text()).body:
 if isinstance(node,ast.Expr)and isinstance(node.value,ast.Call)and isinstance(node.value.func,ast.Name)and node.value.func.id=='call':break
 nodes.append(node)
n={'__file__':str(source)};exec(compile(ast.Module(body=nodes,type_ignores=[]),str(source),'exec'),n)
u=n['u'];put=n['put'];M=n['MAIN'];H=n['HEAP'];mgr=H+0x4000;app=H+0x5000;owner=H+0x6000;items=H+0x7000;gc=H+0x8000
put(M+0x1899458,mgr);put(mgr+0x174,app);put(app,M+0x175332c)
for off,v in[(0x3c,6),(0x44,2),(0x4c,3),(0x84,0)]:put(app+off,v)
u.mem_write(app+0x154,struct.pack('<f',140.0));put(M+0x188b458,owner);put(owner+0xb08,items);u.mem_write(owner+0xb16,bytes([14]));batch=[354]*5+[353]+[355]*6+[358,355];u.mem_write(items,struct.pack('<14H',*batch));put(M+0x188ca48,gc);u.mem_write(gc+0x20,struct.pack('<4I',1340973209,3686438182,4022501443,1259462706))
protected=[(app,0x180),(owner,0xb20),(items,28),(gc,0x30)];before=[bytes(u.mem_read(p,size))for p,size in protected]
# Deterministic wall clock including temporary pacing. No host sleeps or live game.
n['test_ticks']=19_200_000;n['sleep_calls']=[]
exec('''def paced_tick(uc,interrupt,ctx):
 pc=uc.reg_read(UC_ARM_REG_PC);instruction=struct.unpack('<I',uc.mem_read(pc-4,4))[0]
 if instruction==0xef00000b:
  ns=uc.reg_read(UC_ARM_REG_R0)|(uc.reg_read(UC_ARM_REG_R1)<<32)
  sleep_calls.append(ns);globals()['test_ticks']+=ns*19_200_000//1_000_000_000
 else:
  assert instruction==0xef00001e,hex(instruction)
  uc.reg_write(UC_ARM_REG_R0,test_ticks&0xffffffff);uc.reg_write(UC_ARM_REG_R1,test_ticks>>32)
''',n)
n['system_tick'].__code__=n['paced_tick'].__code__
render_original=n['render']
def render_wall():
 n['test_ticks']+=320_000
 return render_original()
n['render']=render_wall
