"""Lightweight compiled-mod Set Builder UI with a read-only current save import."""
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from pathlib import Path
import argparse,json,threading,time,os,urllib.parse
from engine import Engine,ROOT
DEFAULT_SAVE=Path.home()/'.wine/drive_c/users'/os.environ.get('USER','rikiar')/'AppData/Roaming/MHGURecomp/save/save_0/system'
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--save',type=Path,default=DEFAULT_SAVE);p.add_argument('--slot',type=int,default=0);p.add_argument('--port',type=int,default=8780);a=p.parse_args()
 profile=ROOT/'build/ui-preview/profiles'/time.strftime('%Y%m%d-%H%M%S');engine=Engine(a.save,profile,a.slot);stopped=threading.Event()
 def tick():
  while not stopped.is_set():
   started=time.monotonic()
   try:engine.tick()
   except Exception as e:print('Render failed:',e,flush=True);stopped.set()
   # Native Rust runs the search independently at 60 ticks/second.
   stopped.wait(max(.01,.1-(time.monotonic()-started)))
 class Handler(BaseHTTPRequestHandler):
  def reply(self,status,data,kind):self.send_response(status);self.send_header('Content-Type',kind);self.send_header('Cache-Control','no-store');self.send_header('Content-Length',str(len(data)));self.end_headers();self.wfile.write(data)
  def do_GET(self):
   route=self.path.split('?')[0]
   if route=='/':self.reply(200,(ROOT/'tools/native_preview/app.html').read_bytes(),'text/html; charset=utf-8')
   elif route=='/heading.ttf':self.reply(200,(ROOT/'assets/fonts/UtilityHeading.ttf').read_bytes(),'font/ttf')
   elif route=='/native.ttf':self.reply(200,(ROOT/'assets/fonts/UtilityUI.ttf').read_bytes(),'font/ttf')
   elif route=='/frame':
    after=urllib.parse.parse_qs(urllib.parse.urlsplit(self.path).query).get('after',[''])[0]
    self.reply(200,engine.frame_json(after),'application/json')
   else:self.reply(404,b'Not found','text/plain')
  def do_POST(self):
   try:
    if self.path!='/input'or self.headers.get('Sec-Fetch-Site')=='cross-site':raise ValueError('Invalid input origin or route')
    n=int(self.headers.get('Content-Length','0'));assert 0<n<=512
    data=json.loads(self.rfile.read(n));assert isinstance(data,dict)and len(data)==1
    if 'bits'in data:assert type(data['bits'])is int and 0<=data['bits']<65536
    elif 'key'in data:assert type(data['key'])is int and 4<=data['key']<=100
    elif 'click'in data or 'hover'in data:
     point=data.get('click',data.get('hover'));assert isinstance(point,list)and len(point)==2 and all(type(v)in(int,float)for v in point)and 0<=point[0]<2560 and 0<=point[1]<1440
    elif 'wheel'in data:assert data['wheel']in(-1,1)
    else:raise ValueError('Unknown input')
    engine.input(data);self.reply(200,b'{}','application/json')
   except Exception as e:self.reply(400,str(e).encode(),'text/plain')
  def log_message(self,*args):pass
 server=ThreadingHTTPServer(('127.0.0.1',a.port),Handler);threading.Thread(target=tick,daemon=True).start()
 (profile/'server.json').write_text(json.dumps(dict(pid=os.getpid(),port=a.port,source=str(a.save)),indent=2))
 print(f'Set Builder preview: http://127.0.0.1:{a.port}/\nSave: {engine.meta["name"]}, HR {engine.meta["hr"]}, {engine.meta["charms"]} charms\nPrivate settings: {profile}',flush=True)
 try:server.serve_forever()
 finally:stopped.set();server.server_close();engine.close()
if __name__=='__main__':main()
