"""Expand packed ingredient names for source-based ARM fixture selection.

The fixture scripts retain their recipe/material matching and cursor counts;
this helper reads data only, without importing the ARM emulator or preview.
"""
import json
import re

_NAMES = 'pub static MATERIAL_NAMES:&[&str]=&'
_INGREDIENT = re.compile(r'Ingredient\{entry:(\d+),name_id:(\d+),quantity:(\d+),points:(true|false),key:(true|false)\}')


def weapon_source(path):
    source = path.read_text()
    if _NAMES not in source:
        return source  # Older unpacked generated fixtures remain readable.
    names, _ = json.JSONDecoder().raw_decode(source.split(_NAMES, 1)[1])
    if not isinstance(names, list) or not all(isinstance(name, str) for name in names):
        raise ValueError('Invalid generated weapon material names')

    def material(match):
        entry, name, quantity, points, key = match.groups()
        name = json.dumps(names[int(name)], ensure_ascii=False)
        return f'Material{{entry:{entry},name:{name},quantity:{quantity},points:{points},key:{key}}}'

    return _INGREDIENT.sub(material, source)
