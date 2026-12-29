"""Read-only evidence for simple native quest-unlock script cases in MHGU 1.4.

Character+0x2c56d is sMhGameData+0x500's 0xc0-byte story block.
Mapped with native f_440d60 after f_34b0b0, f_5f8de0, f_3979b0,
f_4755f0, f_4639ac and f_707d44, starting at equipment+0x62ee.
This deliberately returns unknown for scripts outside the reviewed direct flag
checks; it does not claim counter visibility or entry eligibility from stars.
"""
import argparse,json,struct,zlib
from pathlib import Path
try:
 from . import save
except ImportError:
 import save

STORY_OFFSET=0x2c56d
STORY_BYTES=0xc0

def story_flags(data,slot=0):
 save.decode(data,slot)  # Reject wrong version, empty slot or malformed header.
 base=0x24+struct.unpack_from('<I',data,0x34+4*slot)[0]
 return data[base+STORY_OFFSET:base+STORY_OFFSET+STORY_BYTES]

def unlock_script(archive):
 """Extract the original check_quest_unlocked resource, never modify the ARC."""
 magic,version,count=struct.unpack_from('<4sHH',archive)
 if magic!=b'ARC\0' or version!=17:raise ValueError('Unsupported village archive')
 for i in range(count):
  name,kind,size,flags,offset=struct.unpack_from('<64sIIII',archive,12+80*i)
  if name.split(b'\0')[0]==b'script\\check_quest_unlocked' and kind==0x5f6a387f:
   data=zlib.decompress(archive[offset:offset+size])
   if len(data)!=(flags&0xffffff):raise ValueError('Invalid unlock script length')
   return data
 raise ValueError('Unlock script missing')

def cases(data):
 version,count=struct.unpack_from('<fI',data)
 if version!=1.0:raise ValueError('Unsupported unlock script')
 records=[];at=8
 for _ in range(count):
  index,op=struct.unpack_from('<IB',data,at);at+=5;args=[]
  for _ in range(2):
   end=data.index(0,at);args.append(data[at:end].decode('ascii'));at=end+1
  records.append((index,op,*args))
 if at!=len(data):raise ValueError('Trailing unlock script bytes')
 out={};i=0
 while i<len(records):
  if records[i][1]!=0x0e:i+=1;continue
  quests=[]
  while i<len(records) and records[i][1]==0x0e:
   _,_,a,b=records[i]
   if a=='[WORK0]' and b.isdigit():quests.append(int(b))
   i+=1
  body=[]
  while i<len(records) and records[i][1] not in(0x23,0x24):body.append(records[i]);i+=1
  for quest in quests:out.setdefault(quest,body)
 return out

def direct_flags(body,flags):
 """Evaluate exact AND-of-story-flags cases; other bytecode stays unknown."""
 if body is None:return dict(appearance=None,flags=[],reason='No reviewed script case')
 required=[];pending=None;ended=False
 for _,op,a,b in body:
  if ended:return dict(appearance=None,flags=[],reason='Instructions after return')
  if op in(0x27,0x26):continue
  if op in range(0x40,0x44) and a.isdigit() and not b and pending is None:
   pending=int(a)
  elif op==0xa1 and(a,b)==('[WORK1]','1') and pending is not None:
   if pending>=8*len(flags):return dict(appearance=None,flags=[],reason='Flag outside saved block')
   required.append(dict(index=pending,set=bool(flags[pending//8]&(1<<(pending&7)))));pending=None
  elif op==3 and pending is None:ended=True
  else:return dict(appearance=None,flags=[],reason='Unsupported script instructions')
 if not ended:return dict(appearance=None,flags=[],reason='Missing return')
 return dict(appearance=all(r['set']for r in required),flags=required,reason='Native direct story-flag checks')

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--save',required=True,type=Path);p.add_argument('--game-dir',required=True,type=Path);p.add_argument('--slot',default=0,type=int);p.add_argument('--quest',required=True,type=int);a=p.parse_args()
 before=a.save.stat();data=a.save.read_bytes();after=a.save.stat()
 if(before.st_mtime_ns,before.st_size)!=(after.st_mtime_ns,after.st_size):raise ValueError('Save changed during audit')
 snapshot=save.decode(data,a.slot);flags=story_flags(data,a.slot)
 script=unlock_script((a.game_dir/'romfs/nativeNX/loc/arc/village/common.arc').read_bytes())
 result=direct_flags(cases(script).get(a.quest),flags)
 result.update(quest=a.quest,hr=snapshot['hr'],save_sha256=snapshot['save_sha256'],scope='Script appearance only; counter tier and quest entry are separate checks')
 print(json.dumps(result,indent=2))
if __name__=='__main__':main()
