"""Native shared-Rust Set Builder and GUI draw recorder; no CPU emulation.
Read-only game save import. All storage is confined to a private preview folder.
"""
from pathlib import Path
import hashlib,json,os,subprocess,threading,time
from save import read
import host_build
ROOT=Path(__file__).resolve().parents[2]
class Engine:
 def __init__(self,source,profile,slot=0):
  self.lock=threading.RLock();self.snapshot=read(source,slot);self.profile=profile;profile.mkdir(parents=True,exist_ok=False)
  for name in ('utility_set_builder.txt','compendium_wishlist.txt','compendium_settings.ini'):
   p=Path(source).parent/name
   if p.is_file():(profile/name).write_bytes(p.read_bytes())
  binary=host_build.prepare(self.snapshot,profile)
  s=self.snapshot;self.meta={k:v for k,v in s.items()if k not in ('equipped','equipment')};self.meta['charms']=len(s['charms']);self.meta['owned']=len(s['owned']);self.meta['backend']='native-rust';self.meta['binary_sha256']=hashlib.sha256(binary.read_bytes()).hexdigest()
  (profile/'snapshot.json').write_text(json.dumps(self.meta,indent=2))
  self.ops=[];self.text=[];self.frames=0;self.instance=str(time.time_ns());self.diagnostics={};self.ready=threading.Event()
  self.errors=(profile/'native-stderr.log').open('w')
  self.process=subprocess.Popen([str(binary)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.errors,text=True,bufsize=1,env={**os.environ,'PREVIEW_PROFILE':str(profile)})
  self.reader=threading.Thread(target=self._read,daemon=True);self.reader.start()
  if not self.ready.wait(15):self.close();raise RuntimeError('Native preview did not publish its initial frame; see '+str(profile/'native-stderr.log'))
 def _read(self):
  for line in self.process.stdout:
   d=json.loads(line);self.ops=d['ops'];self.text=d['text'];self.frames=d['frame'];self.diagnostics=d.get('diagnostics',{});self._publish_frame();self.ready.set()
 def _publish_frame(self):
  frame=dict(ops=self.ops,text=self.text,frame=self.instance+':'+str(self.frames),profile={k:self.meta[k]for k in('name','hr','gender','weapon_slots','charms','owned','save_sha256','modified_at')},diagnostics=self.diagnostics)
  full=json.dumps(frame,separators=(',',':')).encode();unchanged=json.dumps(dict(frame,ops=[]),separators=(',',':')).encode();self._published=(frame,full,unchanged)
 def input(self,data):
  key,value=next(iter(data.items()));args=value if isinstance(value,list)else[value]
  with self.lock:
   self.process.stdin.write(key+' '+' '.join(str(v)for v in args)+'\n');self.process.stdin.flush()
 def frame(self):return dict(self._published[0])
 def frame_json(self,after=''):
  frame,full,unchanged=self._published;return unchanged if after==frame['frame']else full
 def tick(self):
  if self.process.poll()is not None:raise RuntimeError('Native preview exited; see '+str(self.profile/'native-stderr.log'))
 def close(self):
  if self.process.poll()is None:
   self.process.terminate()
   try:self.process.wait(timeout=2)
   except subprocess.TimeoutExpired:self.process.kill();self.process.wait()
  self.errors.close()
