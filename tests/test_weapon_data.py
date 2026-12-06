"""Kiranico and database spellings must join exact SnS level facts."""
import json,re,sqlite3,sys,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
import weapon_data
class WeaponDataTest(unittest.TestCase):
 def test_sword_and_shield_exact_stats_and_recipe_survive_join(self):
  c=sqlite3.connect(':memory:');c.row_factory=sqlite3.Row
  c.executescript('''CREATE TABLE items(_id INTEGER,name TEXT,rarity INTEGER,type TEXT);CREATE TABLE weapons(_id INTEGER,wtype TEXT,attack INTEGER,affinity INTEGER,num_slots INTEGER,element TEXT,element_attack INTEGER,element_2 TEXT,element_2_attack INTEGER,defense INTEGER,upgrade_cost INTEGER,creation_cost INTEGER);CREATE TABLE components(created_item_id INTEGER,component_item_id INTEGER,type TEXT,quantity INTEGER,key INTEGER);INSERT INTO items VALUES(1,'Test Sword 1',3,'Weapon'),(2,'Iron Ore',1,'Item'),(3,'LR Ore Materials',1,'Materials');INSERT INTO weapons VALUES(1,'Sword and Shield',100,15,2,'Fire',20,NULL,0,0,200,100);INSERT INTO components VALUES(1,2,'Create',3,1),(1,2,'Improve',4,0),(1,3,'Create B',20,0);''')
  with tempfile.TemporaryDirectory()as d:
   data=Path(d);(data/'catalog.json').write_text(json.dumps({'items':{'ore':{'id':'item/ore','name':'Iron Ore'}}}));(data/'game-weapons.json').write_text(json.dumps({'weapons':{'1':{'1':'Test Sword'}}}));(data/'game-items.json').write_text(json.dumps({'2':'Iron Ore'}))
   family={'name':'Test Sword','type':'Sword & Shield'};level={'name':'Test Sword','level':1,'attack':100,'stats_text':['','','―――','Rare 3']};key=('sword',1)
   with patch.object(weapon_data,'DATA',data),patch.object(weapon_data,'GENERATED',data):weapon_data.emit(data,[(key,None,0)],{key:(family,level)},{'item/ore':7},c)
   result=(data/'weapon_data.rs').read_text();self.assertIn('("Affinity","15%")',result);self.assertIn('("Slots","2")',result);self.assertIn('("Fire","20")',result);self.assertIn('label:"Forge"',result);self.assertIn('quantity:3',result)
   names=json.loads(re.search(r'pub static MATERIAL_NAMES:&\[&str\]=&([^;]+);',result).group(1))
   self.assertEqual(names,['Iron Ore','LR Ore Materials'])
   packed=re.findall(r'Ingredient\{entry:(\d+),name_id:(\d+),quantity:(\d+),points:(true|false),key:(true|false)\}',result)
   unpacked=[(int(entry),names[int(name)],int(quantity),points=='true',key=='true')for entry,name,quantity,points,key in packed]
   self.assertEqual(unpacked,[(7,'Iron Ore',3,False,True),(65535,'LR Ore Materials',20,True,False),(7,'Iron Ore',4,False,False)])
   self.assertIn("pub items:&'static [Ingredient]",result)
   self.assertIn('pub fn material(&self)->Material',result)
if __name__=='__main__':unittest.main()
