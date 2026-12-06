"""Exercise the compiled Utility Forge disclosure without a game process."""
import sys,tempfile,os
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory() as tmp:
 os.environ['COMPENDIUM_PREVIEW_SETTINGS']=str(Path(tmp)/'settings.ini')
 os.environ['COMPENDIUM_PREVIEW_WISHLIST']=str(Path(tmp)/'wishlist')
 sys.path.insert(0,str(ROOT/'tools'))
 import preview_app
 from unicorn import UC_HOOK_CODE
 from unicorn.arm_const import UC_ARM_REG_R0
 n=preview_app.ns;events=[];opened=False
 watched={}
 for address,name in n['imports'].items():
  if name in ('igTreeNode_Str','igTreePop','igCheckbox','igSliderInt'):
   watched[address]=name;n['imports'][address]=''
 def widget(uc,address,size,ctx):
  if address in watched:
   name=watched[address];events.append(name)
   uc.reg_write(UC_ARM_REG_R0,int(opened and name=='igTreeNode_Str'))
 n['u'].hook_add(UC_HOOK_CODE,widget,begin=n['STUB'],end=n['STUB']+0xffff)
 n['call'](n['symbols']['forge_onImGuiRender'])
 assert events==['igTreeNode_Str'],events
 events.clear();opened=True
 n['call'](n['symbols']['forge_onImGuiRender'])
 assert events==['igTreeNode_Str','igSliderInt','igCheckbox','igTreePop'],events
 print('Compiled ARM Forge settings: closed/open widget visibility and balanced tree passed')
