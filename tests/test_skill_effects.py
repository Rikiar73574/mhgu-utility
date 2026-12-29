"""Skill-effect data contracts shared by native UI and browser preview."""
import json,os,re,sys,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'tools'))
import skill_effects

class SkillEffectsTests(unittest.TestCase):
 def test_numeric_mechanics_and_native_compound_identities(self):
  native={name:''for name in skill_effects.BASE}
  native.update({'Acrobat':'Combines the effects of "Constitution +1" and "Evasion +1".',
                 'Iron Wall':'Combines the effects of "Defense Up (M)" and "Iron Skin".',
                 'Pack Rat':'Combines the effects of "Charm Chaser" and "Gathering +1".'})
  # These families are generated from reviewed numeric formulas.
  native.update({name:''for name in ['Defense Up (M)','Defense Up (L)','Defense Down (M)','Critical Eye +3','Fire Atk +2']})
  descriptions=skill_effects.descriptions(native)
  self.assertIn('1.06',descriptions['Defense Up (L)'][1])
  self.assertIn('0.95',descriptions['Defense Down (M)'][1])
  self.assertIn('10 frames',descriptions['Acrobat'][1])
  self.assertIn('x0.75',descriptions['Acrobat'][1])
  self.assertIn('Defense Up (M)',descriptions['Iron Wall'][1])
  self.assertNotIn('Defense Up (L)',descriptions['Iron Wall'][1])
  self.assertIn('Gathering +1',descriptions['Pack Rat'][1])
  self.assertIn('50% chance',descriptions['Halve Stun'][1])
  self.assertIn('not verified',descriptions['Chance Seizer'][0])
 def test_unknown_or_cyclic_skill_cannot_fall_back_to_vague_native_text(self):
  with self.assertRaises(KeyError):skill_effects.descriptions({'Unknown':'Greatly increases damage.'})
  with self.assertRaises(ValueError):skill_effects.descriptions({'Loop':'Combines the effects of "Loop".'})
 def test_packed_effects_round_trip_utf8_and_repeated_tokens(self):
  texts=['the '*200,'é 猫 '+('the '*100),'the '*200]
  blob,pairs,locations=skill_effects.pack(texts)
  def expand(token):
   a,b=pairs[token]
   return bytes([token])if(a,b)==(0,0)else expand(a)+expand(b)
  self.assertEqual(locations[0],locations[2])
  for original,(offset,length)in zip(texts,locations):
   self.assertEqual(b''.join(expand(t)for t in blob[offset:offset+length]).decode(),original)
 def test_generated_activation_effects_are_complete(self):
  path=ROOT/'build/generated/set_data.rs'
  if not path.is_file():self.skipTest('No local generated game data')
  text=path.read_text();activations=re.findall(r'Activation\{tree:\d+,points:-?\d+,name:("(?:\\.|[^"\\])*")\}',text)
  self.assertGreater(len(activations),300)
  import ast
  def array(name):return ast.literal_eval(text.split('pub static '+name+':')[1].split('=&',1)[1].split(';',1)[0])
  effects=array('EFFECTS');blob=bytes(array('SKILL_TEXT'));blocks=array('SKILL_BLOCKS');native_effects=array('NATIVE_EFFECTS')
  self.assertEqual(len(effects),len(activations))
  from game_names import strings
  source=Path(os.environ.get('MHGU_GAME_DIR','/nonexistent'))/'romfs/nativeNX/eng/table/skillData_eng.gmd'
  expected=None
  if source.is_file():
   rows=strings(source);native={rows[i]:' '.join(rows[i+1].split())for i in range(0,len(rows),2)if rows[i]and rows[i+1].strip()};expected=skill_effects.descriptions(native)
  for i,(name,key)in enumerate(zip(activations,effects)):
   out=skill_effects.unpack_blocks(blob,blocks,key)
   self.assertTrue(out,json.loads(name))
   if expected:
    self.assertEqual(out,expected[json.loads(name)][1])
    self.assertEqual(skill_effects.unpack_blocks(blob,blocks,native_effects[i]),native.get(json.loads(name),''))
