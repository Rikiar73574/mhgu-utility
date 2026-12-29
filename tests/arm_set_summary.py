"""Render a saved mixed set in isolated ARM memory; no game process or saves."""
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
source=ROOT/'tests/arm_set_builder.py'
prefix=source.read_text().split('    press(1<<10);press((1<<10)|(1<<12))')[0]
checks=r'''
    import json
    a=(ROOT/'build/generated/armor_data.rs').read_text()
    d=(ROOT/'build/generated/set_data.rs').read_text()
    c=(ROOT/'build/generated/catalog.rs').read_text()
    names=json.loads('['+re.search(r'pub static TREE_NAMES:[^=]+=&\[(.*?)\];',d,re.S)[1]+']')
    def armor_key(name,slot):
        rows=[row for row in a.splitlines() if 'name:"'+name+'"'in row and 'slot:'+str(slot)+','in row and re.search(r'hunter:(0|2),gender:(0|2),',row)]
        assert rows,name
        return int(re.search(r'key:(\d+)',rows[0])[1])
    keys=[armor_key(name,i)for i,name in enumerate(['Hayabusa Feather','Zinogre Mail S','Ceanataur Braces S','Vaik Faulds S','Black Belt Greaves'])]
    catalog=re.findall(r'Entry\{name:"([^"]*)"',c)
    def jewel(name):
        entry=catalog.index(name)
        row=next(row for row in d.splitlines() if row.startswith('Decoration{')and 'entry:'+str(entry)+','in row)
        return int(re.search(r'native:(\d+)',row)[1])
    trees=[names.index('Pellet S+'),names.index('Crit Element')]
    record=box+0x1c
    u.mem_write(record+0x10,bytes((*trees,4,3,0)))
    fixture_before=bytes(u.mem_read(fixture,0x100000));writes.clear()
    settings='utility-set-builder=1\nvillage=255\nhub=255\nowned_only=0\norder=0,1,2,3\ntrees=default\nbuilds=1\nbuild\nname=Mixed set regression\narmor='+','.join(map(str,keys))+'\ncharm_box=0\ncharm_slots=0\ncharm_trees='+','.join(map(str,trees))+'\ncharm_points=4,3\njewels=4\n'
    for name,gear in [('Chain Jwl 1',2),('Razor Jwl 1',3),('Chain Jwl 1',3),('Razor Jwl 1',6)]:settings+='jewel='+str(jewel(name))+','+str(gear)+'\n'
    settings+='goals=0\nweapon=2,0,0,1\nendbuild\nend\n'
    path.with_suffix('.set-builder.txt').write_text(settings)
    press(1<<10);press((1<<10)|(1<<12))
    for _ in range(5):press(1<<7)
    press(1)
    out=click('Saved builds');out=click('Open')
    assert 'Chain Crit  2 / 10'in out,out
    assert 'Build status'in out,out
    assert any('BL' in t and 'HR 999' in t and '3 Charms' in t for t in out),out
    assert not any('owned charms' in t or 'Male  Blademaster' in t for t in out),out
    assert any('Def 'in t for t in out)and any('Expert' in t for t in out),out
    assert 'No sockets' not in out,out
    assert not any(t in ('Head','Chest','Arms','Waist','Legs')for t in out),out
    assert 'Torso Up - chest skill copy'in out,out
    assert any('(Torso Up)' in t for t in out),out
    assert not any(t.startswith('All 8 skill trees')for t in out),out
    press(1<<14);out=n['texts'];assert any('On critical hits' in t or 'sharpness costs' in t for t in out),out
    press(1<<12)
    assert any('3 active skills'in t for t in out),out
    assert not any('Torso Up  1 / 10'in t for t in out),out
    # Every skill label lies above the footer, without overlapping its neighbor.
    labels=[op for op in n['drawops'] if op[0]=='text'and op[2][1]in [t for t in out if ' / 'in t and not t.startswith(('Build ','All '))]]
    assert 'Chain Crit  2 / 10'in [op[2][1]for op in labels]
    assert not writes and bytes(u.mem_read(fixture,0x100000))==fixture_before
    n['preview']('native-set-builder-summary-eight.png')
    out=click('Add 5 missing armor');assert 'Wishlist: 5 added, 0 already listed, 0 owned.'in out,out
    before=path.read_text();out=click('Missing armor already wishlisted')
    assert 'Wishlist: 0 added, 5 already listed, 0 owned.'in out,out
    assert path.read_text()==before,'Repeated add removed or duplicated an existing wishlist entry'
    n['preview']('native-set-builder-wishlist-feedback.png')
    print('PASS: eight mixed-set skill trees, Chain Crit 2/10, Torso copy label, three activated skills; native character memory unchanged',flush=True)
'''
exec(compile(prefix+checks,str(source),'exec'),{'__file__':str(source),'__name__':'summary_regression'})
