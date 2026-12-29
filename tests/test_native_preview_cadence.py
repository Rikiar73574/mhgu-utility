"""Preview frame publication must remain readable while ARM work owns its lock."""
import importlib.util,json,sys,threading,unittest
from pathlib import Path
from unittest.mock import patch
SOURCE=Path(__file__).resolve().parents[1]/'tools/native_preview'
sys.path.insert(0,str(SOURCE))
spec=importlib.util.spec_from_file_location('cadence_engine',SOURCE/'engine.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

class PreviewCadenceTests(unittest.TestCase):
 def engine(self):
  e=m.Engine.__new__(m.Engine);e.lock=threading.RLock();e.instance='test';e.frames=0
  e.meta=dict(name='Hunter',hr=4,gender=0,weapon_slots=2,charms=435,owned=20,save_sha256='abc',modified_at=1)
  e.ops=[];e.text=[];e.diagnostics={}
  e.ops=[('text',[10,20,24],(123,'Searching focused'))];e.text=['Searching focused'];e.frames=1
  e._publish_frame();return e
 def test_completed_frame_can_be_read_during_arm_render(self):
  e=self.engine();ready=threading.Event();release=threading.Event()
  def render():
   with e.lock:ready.set();release.wait(2)
  t=threading.Thread(target=render);t.start();self.assertTrue(ready.wait(1))
  done=threading.Event();result=[]
  def read():result.append(e.frame());done.set()
  reader=threading.Thread(target=read);reader.start()
  try:self.assertTrue(done.wait(.1),'GET /frame waited for the ARM render lock')
  finally:release.set();t.join();reader.join()
  self.assertEqual(result[0]['frame'],'test:1')
 def test_json_is_cached_and_unchanged_response_keeps_metadata(self):
  e=self.engine()
  with patch.object(m.json,'dumps',side_effect=AssertionError('serialized inside GET')):
   full=json.loads(e.frame_json());unchanged=json.loads(e.frame_json('test:1'))
  self.assertTrue(full['ops']);self.assertEqual(unchanged['ops'],[])
  self.assertEqual(full['profile'],unchanged['profile']);self.assertEqual(full['text'],unchanged['text'])
  self.assertEqual(json.loads(e.frame_json())['ops'],full['ops'])
 def test_idle_tick_does_not_run_arm(self):
  e=self.engine();e.text=['Search paused. Y resumes.'];e.process=type('Process',(),{'poll':lambda self:None})();e.tick();self.assertEqual(e.frames,1)

if __name__=='__main__':unittest.main()
