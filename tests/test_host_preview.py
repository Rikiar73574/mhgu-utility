"""The browser preview must run shared Rust code natively, without a game CPU."""
import importlib.util,sys,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'tools/native_preview'))
class HostPreviewTests(unittest.TestCase):
 def test_backend_has_no_arm_emulator_dependency(self):
  source=(ROOT/'tools/native_preview/engine.py').read_text()
  self.assertNotIn('arm_set_builder.py',source)
  self.assertNotIn("['u'].mem_",source)
  self.assertIn('host_build',source)
 def test_host_build_reuses_optimizer_and_view(self):
  spec=importlib.util.spec_from_file_location('host_build',ROOT/'tools/native_preview/host_build.py')
  m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
  source=m.shared_sources()
  for name in ['set_builder','set_solver','set_offense','set_builder_view','set_workbench','set_saved']:
   self.assertIn(name,source)
  self.assertNotIn('unicorn',source.lower())
if __name__=='__main__':unittest.main()
