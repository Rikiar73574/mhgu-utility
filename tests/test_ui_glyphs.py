import sys,unittest
from pathlib import Path
from PIL import Image
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
from ui_glyphs import prepare,rgb565
class GlyphTests(unittest.TestCase):
 def test_armor_and_charm_keep_enough_pixels_for_1440p(self):
  im=Image.new('RGBA',(100,100),'white')
  self.assertEqual(prepare('icon_armor_body',im).size,(40,40));self.assertEqual(prepare('icon_talisman',im).size,(40,40));self.assertEqual(prepare('other',im).size,(24,24))
 def test_quantization_preserves_alpha_and_nearby_colors(self):
  c=0x8fabcdef;q=rgb565(c);self.assertEqual(c>>24,q>>24)
  for shift,limit in [(0,7),(8,3),(16,7)]:self.assertLessEqual(abs((c>>shift&255)-(q>>shift&255)),limit)
