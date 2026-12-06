"""Controller reachability and inline glyphs in the isolated compiled picker."""
import ast
from pathlib import Path
source = Path(__file__).with_name('arm_set_builder.py')
tree = ast.parse(source.read_text())
block = next(n for n in tree.body if isinstance(n, ast.With))
block.body = [n for n in block.body if n.lineno < 95]
block.body += ast.parse('''
press(1<<10);press((1<<10)|(1<<12))
for _ in range(5):press(1<<7)
out=click('Open Set Builder')
assert not any('R3: upgrades' in t or 'LT / RT: category' in t for t in out),('detached text legend',out)
# Right enters column two; Left returns to column one before reaching options.
press(1<<14);press(1<<12);press(1<<12)
press(1) # Toggle the focused Suggest weapon option.
settings=path.with_suffix('.set-builder.txt')
assert 'suggest_weapons=1' in settings.read_text(),('Left did not reach weapon suggestions',settings.read_text())
press(1<<15);out=press(1)
assert 'Weapon target' in out and 'Choose an option. Back cancels without changing it.' in out,('target dropdown unreachable',out)
for _ in range(3):press(1<<15)
press(1)
assert 'weapon_target=28' in settings.read_text(),settings.read_text()
# Right returns to skills; B selects rather than reopening the target dropdown.
out=press(1<<14);out=press(1)
assert any('(1 / 6)' in t for t in out),out
assert 'Choose an option. Back cancels without changing it.' not in out
assert not writes and bytes(u.mem_read(fixture,0x100000))==fixture_before
print('PASS: inline glyphs; column navigation; controller weapon toggle/target dropdown; return to skill selection')
''').body
module=ast.Module(body=tree.body[:tree.body.index(block)]+[block],type_ignores=[])
exec(compile(ast.fix_missing_locations(module),str(source),'exec'),{'__file__':str(source),'__name__':'builder_search_controls'})
