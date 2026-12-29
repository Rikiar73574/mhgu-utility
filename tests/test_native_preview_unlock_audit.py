import struct,sys,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools/native_preview'))
import quest_unlock_audit as audit

class UnlockAuditTests(unittest.TestCase):
 def test_advanced_six_star_brachydios_uses_saved_story_flag(self):
  # Original quest637 case: Village6 is HR; its individual flag is decisive.
  body=[(395,0x27,'',''),(396,0x26,'',''),(397,0x41,'685',''),(398,0xa1,'[WORK1]','1'),(399,3,'','')]
  flags=bytearray(audit.STORY_BYTES)
  self.assertFalse(audit.direct_flags(body,flags)['appearance'])
  flags[685//8]|=1<<(685&7)
  self.assertTrue(audit.direct_flags(body,flags)['appearance'])
 def test_unsupported_quest_clear_or_branch_stays_unknown(self):
  for op in(0x75,0x07):
   self.assertIsNone(audit.direct_flags([(1,op,'637',''),(2,3,'','')],bytes(audit.STORY_BYTES))['appearance'])
 def test_story_flag_comes_from_selected_character_block(self):
  data=bytearray(audit.save.SIZE);base=0x18cc9c
  struct.pack_into('<I',data,0x1c,len(data)-0x24);data[0x28]=1
  struct.pack_into('<I',data,0x34,base-0x24);data[base:base+4]=b'Test'
  struct.pack_into('<H',data,base+0x28,4);struct.pack_into('<HH',data,base+0x110,7,1)
  data[base+audit.STORY_OFFSET+685//8]|=1<<(685&7)
  flags=audit.story_flags(data)
  self.assertEqual(len(flags),audit.STORY_BYTES)
  self.assertTrue(flags[685//8]&(1<<(685&7)))
 def test_missing_case_is_unknown(self):
  self.assertIsNone(audit.direct_flags(None,bytes(audit.STORY_BYTES))['appearance'])

if __name__=='__main__':unittest.main()
