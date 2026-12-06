"""ARM appraisal pacing, wall-clock estimates, native timer and release checks."""
from pathlib import Path
source=Path(__file__).with_name('arm_charm_native_panel.py').read_text()
exec(source.split('# Reopen; completing')[0])
# Open with an advancing RNG, like the real end screen.
n['hid'](1<<5);n['render']();n['hid'](0)
def step():
 x,y,z,w=struct.unpack('<4I',u.mem_read(gc+0x20,16));t=(x^(x<<15))&0xffffffff
 u.mem_write(gc+0x20,struct.pack('<4I',y,z,w,(w^(w>>21)^t^(t>>4))&0xffffffff))
for _ in range(6000):
 step();before_rng=bytes(u.mem_read(gc+0x20,16));before_timer=bytes(u.mem_read(app+0x154,4));n['render']()
 assert bytes(u.mem_read(gc+0x20,16))==before_rng
 assert bytes(u.mem_read(app+0x154,4))==before_timer
 if n['sleep_calls']:break
else:raise AssertionError(('No slowdown near a target',labels[7]))
assert '10 FPS'in labels[7],labels[7]
assert all(0<ns<=200_000_000 for ns in n['sleep_calls'])
# Keep timing in real elapsed seconds instead of the ImGui 100ms clamp.
assert 'APPRAISE NOW'not in labels[7]
assert 'COL 56FF56FF'not in labels[7]
assert 'press in ~'in labels[7]or 'press now (estimate, manual)'in labels[7]or 'manual timing unverified'in labels[7]
assert 'estimated'in labels[7]or 'measuring RNG pace'in labels[7]
# Freeze RNG externally: slowdown must still expire and never rearm this target.
for _ in range(80):n['render']()
bounded=len(n['sleep_calls'])
for _ in range(160):n['render']()
assert len(n['sleep_calls'])==bounded,'slowdown continued or rearmed for the whole search'
assert 'Normal FPS'in labels[7],labels[7]
n['hid'](1<<5);count=len(n['sleep_calls']);n['render']();n['hid'](0)
for _ in range(5):n['render']()
assert len(n['sleep_calls'])==count,'pacing remained after closing'
# Normal Appraise is untouched, and leaving the appraisal scene cannot pace.
assert n['hid'](1)==1;n['hid'](0);put(app+0x44,3);n['render']()
assert len(n['sleep_calls'])==count
print('PASS: actual ARM sleep syscall only near selected target; no RNG/timer writes; stops on close and scene exit')
