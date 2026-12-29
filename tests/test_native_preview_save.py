import importlib.util,unittest,struct,tempfile,hashlib
from pathlib import Path
source=Path(__file__).resolve().parents[1]/'tools/native_preview/save.py'
spec=importlib.util.spec_from_file_location('save_preview_reader',source);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def fixture():
 b=bytearray(m.SIZE);base=0x18cc9c;struct.pack_into('<I',b,0x1c,m.SIZE-0x24);b[0x28]=1;struct.pack_into('<I',b,0x34,base-0x24);b[base:base+4]=b'Test';struct.pack_into('<H',b,base+0x28,5);b[base+0x23b4b]=1;struct.pack_into('<HH',b,base+0x110,7,1)
 r=base+0x62ee+37*36;struct.pack_into('<HH',b,r,6,1);b[r+12:r+17]=bytes([18,40,5,254,3]);return b
class SavePreviewTests(unittest.TestCase):
 def test_reads_real_layout_and_signed_secondary_without_touching_input(self):
  b=fixture();before=bytes(b);s=m.decode(b);self.assertEqual((s['name'],s['hr'],s['gender']),('Test',5,1));self.assertEqual(s['charms'],[dict(box_index=37,slots=3,trees=[18,40],points=[5,-2])]);self.assertEqual(bytes(b),before)
 def test_rejects_empty_or_wrong_format(self):
  b=fixture();b[0x28]=0
  with self.assertRaises(ValueError):m.decode(b)
  with self.assertRaises(ValueError):m.decode(bytes(20))
 def test_rejects_invalid_charms_instead_of_silently_discarding(self):
  b=fixture();b[0x18cc9c+0x62ee+37*36+16]=4
  with self.assertRaises(ValueError):m.decode(b)
 def test_files_are_read_only(self):
  with tempfile.TemporaryDirectory()as d:
   p=Path(d)/'system';p.write_bytes(fixture());before=p.read_bytes();s=m.read(p);self.assertEqual(p.read_bytes(),before);self.assertEqual(s['save_sha256'],hashlib.sha256(before).hexdigest())
if __name__=='__main__':unittest.main()
