"""Compiled ARM town settings and private-file persistence; no real save/process."""
import ast,sys,tempfile,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];source=ROOT/'tests/arm_smoke.py';prefix=[]
for node in ast.parse(source.read_text()).body:
 if isinstance(node,ast.Expr)and isinstance(node.value,ast.Call)and isinstance(node.value.func,ast.Name)and node.value.func.id=='call':break
 prefix.append(node)
n={'__file__':str(source)};exec(compile(ast.Module(body=prefix,type_ignores=[]),str(source),'exec'),n)
sys.path.insert(0,str(ROOT/'tools'));import preview_storage

def run(folder,reload=False):
 folder=Path(folder);path=folder/'wishlist.txt';path.touch(exist_ok=True);preview_storage.install(n,path)
 n['call'](n['symbols']['forge_onInit'])
 def render():return n['render']()
 def press(bits):
  n['hid'](0);render();n['hid'](bits);render();n['hid'](0);return render()
 def click(label):
  texts=n['drawops'];matches=[o for o in texts if o[0]=='text'and o[2][1]==label];op=matches[-1]if label=='Back'else matches[0]
  n['touch']=((op[1][0]+3)/1.125,(op[1][1]+3-45)/1.125);render();n['touch']=None;return render()
 press(1<<10);press((1<<10)|(1<<12));out=click('Charm Sniper');target=path.with_suffix('.charm-targets.ini')
 assert 'Any enabled target may match. Points and slots are minimums.'in out,out
 assert not any('Type to search'in t for t in out),'settings exposed general search'
 if reload:
  assert 'input-lead-ms=25'in target.read_text(),target.read_text();assert 'slowdown-fps=5'in target.read_text();assert 'slowdown-window-ms=2500'in target.read_text();assert any('Attack +4  +  Expert +2' in t for t in out),out;print('PASS: saved charm targets reload in fresh ARM instance');return
 assert target.exists(),'target defaults not created'
 assert 'input-lead-ms='not in target.read_text() or 'input-lead-ms=0'in target.read_text()
 # Select the lead row after the tier's seven presets; right adjusts and persists.
 for _ in range(7):press(1<<15)
 press(1<<14);assert 'input-lead-ms=25'in target.read_text(),target.read_text()
 for _ in range(7):out=press(1<<13)

 out=click('Slowdown settings');assert 'Automatic slowdown'in out,out
 # Keyboard/controller adjustment saves the configured cap and toggle.
 press(1);assert 'slowdown-enabled=0'in target.read_text()
 press(1);assert 'slowdown-enabled=1'in target.read_text()
 press(1<<15)
 for _ in range(5):press(1<<12)
 assert 'slowdown-fps=5'in target.read_text()
 press(1<<15);press(1<<12);assert 'slowdown-window-ms=2500'in target.read_text()
 out=click('Back')
 first=next(t for t in out if t.startswith('Attack +7'))
 out=click(first);assert any('Edit target'in t for t in out),out
 click('Minimum primary points')
 for _ in range(3):out=press(1<<12)
 out=click('Second skill (optional)');assert 'Choose second skill'in out
 # Picker is paged. Move until Expert is visible, then choose it.
 for _ in range(20):
  if 'Expert'in out:break
  out=press(1<<14)
 assert 'Expert'in out,out;out=click('Expert')
 click('Minimum second points');press(1<<14)
 out=click('Save target');assert '354,18,4,70,2,2,1' in target.read_text(),target.read_text()
 assert any('Attack +4  +  Expert +2'in t for t in out),out
 before=target.read_bytes();press(1);press(1<<15);press(1<<15);press(1<<12);press(2)
 assert target.read_bytes()==before,'cancelling changed saved targets'
 subprocess.run([sys.executable,__file__,'--reload',str(folder)],check=True)
 print('PASS: editable tier presets, two skills/minimums, mouse/controller UI, private persistence and cancellation')
if '--reload'in sys.argv:run(sys.argv[-1],True)
else:
 with tempfile.TemporaryDirectory(prefix='charm-config-')as folder:run(folder)
