"""Native-panel routing and ownership regression in isolated ARM memory."""
from pathlib import Path
exec(Path(__file__).with_name('arm_appraisal_fixture.py').read_text())
from unicorn import UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0,UC_ARM_REG_R1,UC_ARM_REG_R2,UC_ARM_REG_R3,UC_ARM_REG_LR,UC_ARM_REG_PC
ui=H+0xa000;array=H+0xa300;holder=H+0xa500;vector=H+0xa900
put(app+0x34,array);put(array,ui);put(ui,M+0x1775b7c);put(ui+0x24,holder);put(holder+0x298,49);put(holder+0xf8,vector)
banks={}
for i,index in enumerate([4,6,7,8,26,48]):
 p=H+0xb000+i*0x300;banks[index]=p;put(vector+index*4,p);put(p+0xa4,0x3f800000);put(p+0x94,0x435e0000)
 if index in[6,7,8]:
  mapping=p+0x180;msg=p+0x200;put(p+0xd8,mapping);put(mapping+4,msg);put(msg,M+0x178fdc8);put(msg+0x50,2);put(msg+0xc0,22);put(msg+0xc4,22);u.mem_write(msg+0x10,struct.pack("<f",1.));u.mem_write(msg+0x24,struct.pack("<f",1.));u.mem_write(msg+0x40,struct.pack("<2f",32.,139.))
u.mem_write(banks[48]+0x94,struct.pack('<f',188.))
labels={}
def native(cpu,at,size,ctx):
 if at==M+0x56e808:
  bank=cpu.reg_read(UC_ARM_REG_R1);ptr=cpu.reg_read(UC_ARM_REG_R3);labels[bank]=bytes(u.mem_read(ptr,768)).split(b'\0')[0].decode();
  if bank==8:u.mem_write(banks[8]+0x200+0xac,struct.pack('<f',len(labels[bank])*6.))
  cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR))
 elif at==M+0x56e530:cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR))
u.hook_add(UC_HOOK_CODE,native,begin=M+0x56e808,end=M+0x56e808)
u.hook_add(UC_HOOK_CODE,native,begin=M+0x56e530,end=M+0x56e530)
hooks={};original=n['STUB']+0x1900;u.mem_write(original,bytes.fromhex('1eff2fe1'))
def observer(cpu,at,size,ctx):
 if n['imports'].get(at)=='forge_hook_create' and cpu.reg_read(UC_ARM_REG_R1)==M+0x38a6a4:
  hooks['batch']=cpu.reg_read(UC_ARM_REG_R2);put(cpu.reg_read(UC_ARM_REG_R3),original);cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR));return True
 if n['imports'].get(at)=='forge_hook_create' and cpu.reg_read(UC_ARM_REG_R1)==M+0x624d00:
  hooks['color']=cpu.reg_read(UC_ARM_REG_R2);put(cpu.reg_read(UC_ARM_REG_R3),original+4);u.mem_write(original+4,bytes.fromhex('1eff2fe1'));cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR));return True
 if at==original+4:
  put(banks[7]+0x200+0xbc,0xff555555);cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR));return True
 if at==original:
  output=H+0xe000;put(app+0x7c,output);put(app+0x84,14);u.mem_write(output+0x18,bytes([18,0,7,0,2]));put(app+0x44,3);cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR));return True
 return False
n['storage_callback']=observer

# Existing UI mods may already own the native refresh, colour and transaction
# entries. Forge must receive chained registrations rather than losing hooks.
for pc in [0x624bf8,0x624d00,0x38a6a4]:
 put(M+pc,0xe51ff004);put(M+pc+4,original)
n['call'](n['symbols']['forge_onInit']);assert 'color'in hooks and 'batch'in hooks,hooks;n['hid'](0);out=n['render']();assert '<ICON ANALOG_RS>'in labels[6];assert 'Charm Sniper'not in out,'old overlay was drawn'
# An earlier native refresh can reset the Appraise label without changing our
# collapsed panel text. The next render must restore its hold-R3 hint anyway.
labels[6]='Appraise';n['render']();assert 'Hold <ICON ANALOG_RS>'in labels[6],labels
# R3 alone opens the native expansion, and remains available to native input.
assert n['hid'](1<<5)==1<<5;n['render']();n['hid'](0);n['render']()
assert 'Charm Sniper'in labels[7],labels
assert '<COL FFFFFFFF>'in labels[7],labels[7]
assert struct.unpack('<f',u.mem_read(banks[4]+0xa4,4))[0]==18.
assert struct.unpack('<f',u.mem_read(banks[26]+0x94,4))[0]==430.
assert struct.unpack('<f',u.mem_read(banks[48]+0x94,4))[0]==430.,'storage-count timer group overlaps predictions'
n['call'](hooks['color'],ui,0,0)
assert n['get'](banks[7]+0x200+0xbc)==0xffffffff,'native disabled grey overwrote prediction text'
assert 'Input lead: 0ms (estimate only; uncalibrated)' in labels[7],labels[7]
assert '[-]'not in labels[7]and '[+]'not in labels[7]
assert '<ICON PAD_L> / <ICON PAD_R>: choose desired'in labels[7],labels[7]
assert '<ICON ANALOG_LS>'in labels[7],labels[7]
assert n['hid'](1)==1,'native Appraise blocked';n['render']();n['hid'](0);n['render']()
assert [bytes(u.mem_read(p,size))for p,size in protected if p!=app]==[before[i]for i,(p,size)in enumerate(protected)if p!=app],'native RNG/rewards changed'
# R3 closes and restores frame/timer/text style.
n['hid'](1<<5);n['render']();n['hid'](0);n['render']()
assert struct.unpack('<f',u.mem_read(banks[4]+0xa4,4))[0]==1.
assert struct.unpack('<f',u.mem_read(banks[26]+0x94,4))[0]==222.
assert struct.unpack('<f',u.mem_read(banks[48]+0x94,4))[0]==188.,'storage-count timer position not restored'
n['call'](hooks['color'],ui,0,0)
assert n['get'](banks[7]+0x200+0xbc)==0xff555555,'closed native menu colouring was overridden'
print('PASS: native Appraise R3 glyph; R3 toggles native frame; restores layout; no ImGui panel and no RNG/reward mutation; Appraise passes through')

# Reopen; completing the native transaction restores the native panel before feedback.
n['hid'](1<<5);n['render']();n['hid'](0)
for _ in range(1600):
 n['render']()
 if ' RNG;'in labels[7]:break
else:raise AssertionError('No target found')
# Let multiple different desired charms populate, then select without mouse input.
def press(bits):
 n['hid'](bits);n['render']();n['hid'](0);n['render']()
def choice():
 import re
 m=re.search(r'desired (\d+)/(\d+)',labels[7]);return tuple(map(int,m.groups()))if m else(0,0)
for _ in range(1600):
 n['render']()
 if choice()[1]>=2:break
else:raise AssertionError(('Need two distinct selectable groups',labels[7]))
first=choice();press(1<<7);second=choice();assert second[0]==first[0]+1,(first,second,labels[7])
# No button repeat on a held shoulder; no confirm needed to pin the new target.
n['hid'](1<<7);n['render']();held=choice()
for _ in range(3):n['render']()
assert choice()[0]==held[0];n['hid'](0);n['render']()
press(1<<6);assert choice()[0]==second[0],labels[7]
press(1<<6);assert choice()[0]==first[0],labels[7]
# Wrap across every available desired charm, including list page boundaries.
count=choice()[1]
for expected in range(2,count+1):
 press(1<<7);assert choice()[0]==expected,labels[7];assert 'SELECTED'in labels[7],labels[7]
press(1<<7);assert choice()[0]==1,labels[7]
# Keyboard equivalents use the same pinned selection and batch mode.
n['key_pressed'].add(79);n['render']();n['key_pressed'].clear();n['render']();assert choice()[0]==2,labels[7]
n['key_pressed'].add(80);n['render']();n['key_pressed'].clear();n['render']();assert choice()[0]==1,labels[7]
press(1<<4);assert '<ICON PAD_L> / <ICON PAD_R>: batch page'in labels[7],labels[7]
assert 'TARGET #'in labels[7],labels[7]
first_batch=labels[7];press(1<<7);assert labels[7]!=first_batch,labels[7]
press(1<<4);assert '<ICON PAD_L> / <ICON PAD_R>: choose desired'in labels[7],labels[7]
assert choice()[0]==first[0],labels[7]
# UI browsing must not touch the live RNG, reward list or timer.
assert [bytes(u.mem_read(p,size))for p,size in protected if p!=app]==[before[i]for i,(p,size)in enumerate(protected)if p!=app]
assert n['hid'](1)==1,'native Appraise blocked after choosing desired charm'
n['hid'](0);n['render']()
print('PASS: controller desired selection, pinned highlight, full batch paging, and native Appraise passthrough')
n['call'](hooks['batch'],app);out=n['render']()
assert any(('Missed by ~'in t and 'frames' in t and 'ms too soon'in t)or ('Appraised too soon'in t and 'RNG advances'in t)or 'Desired charm obtained'in t for t in out),out
assert struct.unpack('<f',u.mem_read(banks[4]+0xa4,4))[0]==1.
assert n['hid'](1)==1
print('PASS: native Appraise observer retains actual result feedback and restores the borrowed widgets')
