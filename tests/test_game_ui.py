"""Native bitmap font conversion preserves glyph shapes and proportional metrics."""
import io,sys,unittest
from pathlib import Path
from PIL import Image
from fontTools.ttLib import TTFont
from fontTools.pens.areaPen import AreaPen
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
from game_ui import font_bytes
class NativeFontTest(unittest.TestCase):
 def test_holes_and_proportional_advance_survive_conversion(self):
  ring=Image.new('L',(3,3),255);ring.putpixel((1,1),0)
  font=TTFont(io.BytesIO(font_bytes({ord('I'):(ring,4),ord('W'):(ring,8)})))
  cmap=font.getBestCmap();self.assertEqual(font['hmtx'].metrics[cmap[ord('I')]][0],4*64)
  self.assertEqual(font['hmtx'].metrics[cmap[ord('W')]][0],8*64)
  pen=AreaPen(font.getGlyphSet());font.getGlyphSet()[cmap[ord('I')]].draw(pen)
  self.assertEqual(abs(pen.value),8*64*64)
class ScalableFontTest(unittest.TestCase):
 def test_vector_curves_and_layout_widths_match_embedded_font(self):
  import re,ast
  root=Path(__file__).resolve().parents[1];font=TTFont(root/'assets/fonts/UtilityUI.ttf');source=(root/'mod/src/ui_font.rs').read_text();widths=dict(ast.literal_eval(re.search(r'WIDTHS:[^=]+=&(\[.*\]);',source)[1]));height=font['hhea'].ascent-font['hhea'].descent
  for c in map(ord,'Open Set Builder'):
   glyph=font.getBestCmap()[c];self.assertEqual(widths[c],round(font['hmtx'][glyph][0]*1024/height))
  outline=font['glyf'][font.getBestCmap()[ord('O')]];self.assertTrue(any(not(flag&1)for flag in outline.flags),'font must retain genuine Bezier curves')

class HeadingFontTest(unittest.TestCase):
 def test_title_glyphs_curves_and_cap_height_layout(self):
  import re,ast
  root=Path(__file__).resolve().parents[1];path=root/'assets/fonts/UtilityHeading.ttf';font=TTFont(path)
  source=(root/'mod/src/heading_font.rs').read_text();widths=dict(ast.literal_eval(re.search(r'WIDTHS:[^=]+=&(\[.*\]);',source)[1]))
  height=font['hhea'].ascent-font['hhea'].descent;cap=font['OS/2'].sCapHeight
  scale=float(re.search(r'SCALE:f32=([0-9.]+)',source)[1]);top=float(re.search(r'TOP:f32=([0-9.]+)',source)[1])
  self.assertAlmostEqual(scale*cap/height,1.0,places=7)
  self.assertAlmostEqual(top,(font['hhea'].ascent-cap)/cap,places=7)
  for c in set(map(ord,'MHGU UtilitySet Builder')):
   glyph=font.getBestCmap()[c];self.assertEqual(widths[c],round(font['hmtx'][glyph][0]*1024/height))
  self.assertGreater(widths[ord('M')],widths[ord('i')])
  glyph=font['glyf'][font.getBestCmap()[ord('G')]]
  self.assertTrue(any(not(flag&1)for flag in glyph.flags),'header font must retain genuine Bezier curves')
  self.assertIn('Noto Project Authors',font['name'].getDebugName(0))
  self.assertIn('SIL Open Font License',font['name'].getDebugName(13))
  self.assertLess(path.stat().st_size,10240,'title-only font should remain below 10 KiB')

class SymbolFontTest(unittest.TestCase):
 def test_symbol_subset_preserves_native_coverage_and_outlines(self):
  from fontTools.pens.recordingPen import RecordingPen
  root=Path(__file__).resolve().parents[1];path=root/'assets/fonts/UtilitySymbols.ttf';font=TTFont(path)
  # The native source contains left/right arrows and star; its other requested
  # merge-range codepoints (up arrow/triangle) have always been absent.
  self.assertEqual(set(font.getBestCmap()),{0x2190,0x2192,0x2605})
  self.assertLess(path.stat().st_size,4096)
  source=root/'build/data/game-ui/native.ttf'
  if source.exists():
   native=TTFont(source)
   for c,glyph in font.getBestCmap().items():
    original=native.getBestCmap()[c]
    self.assertEqual(font['hmtx'][glyph],native['hmtx'][original])
    a=RecordingPen();b=RecordingPen()
    font.getGlyphSet()[glyph].draw(a);native.getGlyphSet()[original].draw(b)
    self.assertEqual(a.value,b.value)
