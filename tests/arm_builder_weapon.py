"""Focused compiled-plugin navigation check; isolated memory and storage only."""
import ast
from pathlib import Path
source = Path(__file__).with_name('arm_set_builder.py')
tree = ast.parse(source.read_text())
fixture = next(n for n in tree.body if isinstance(n, ast.With))
fixture.body = [n for n in fixture.body if n.lineno < 95]
fixture.body += ast.parse('''
press(1<<10);press((1<<10)|(1<<12))
for _ in range(5):out=press(1<<7)
click('Open Set Builder');press(1<<2)
for _ in range(2500):
    out=render()
    if 'Build status' in out:break
else:raise AssertionError(('No build fixture',out))
assert any('Sustained index' in t for t in out),('sustained estimate missing',out)
assert any('Equipped cycle' in t for t in out),('equipped sustained comparison missing',out)
press(1<<2) # Freeze the fixture so identity does not change while checking it.
for _ in range(6):out=press(1<<15)
weapon=next(t for t in out if ' Lv' in t)
result=next(t for t in out if t.startswith('Build 1 /'))
out=press(1)
assert 'Crafting materials' in out and 'Build status' not in out, ('B did not open weapon tree',out)
assert any(t.startswith(weapon.split(' Lv')[0]) for t in out),('wrong weapon',weapon,out)
out=press(2)
assert 'Build status' in out and result in out and weapon in out,('Back lost build',out)
out=click(weapon)
assert 'Crafting materials' in out and 'Build status' not in out,('click did not open tree',out)
out=press(2)
assert 'Build status' in out and weapon in out
assert not writes and bytes(u.mem_read(fixture,0x100000))==fixture_before
print('PASS: B and click open the selected weapon tree; Back preserves the build; game fixture unchanged')
''').body
module = ast.Module(body=tree.body[:tree.body.index(fixture)] + [fixture], type_ignores=[])
exec(compile(ast.fix_missing_locations(module), str(source), 'exec'), {'__file__':str(source), '__name__':'builder_weapon_navigation'})
