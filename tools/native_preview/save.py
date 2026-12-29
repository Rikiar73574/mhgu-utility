"""Read-only MHGU 1.4 save snapshot. No save writer is implemented.
Layout cross-check: Dawnshifter/MHXXSwitchSaveEditor Data/Offsets.cs and
Forms/EditTalismanDialog.cs (36-byte equipment, type/level at +0, ID +2,
charm trees +12/+13, signed points +14/+15, sockets +16).
"""
from pathlib import Path
import hashlib,struct
SIZE=0x4eb8bc

def decode(data,slot=0):
 if len(data)!=SIZE or struct.unpack_from('<I',data,0x1c)[0]+0x24!=SIZE:raise ValueError('Expected an unencrypted MHGU 1.4 system save')
 if not 0<=slot<3:raise ValueError('Character slot must be 0, 1 or 2')
 if not data[0x28+slot]:raise ValueError('Selected character slot is empty')
 base=0x24+struct.unpack_from('<I',data,0x34+4*slot)[0]
 if base<0x127899 or base+0x23bb6>=len(data):raise ValueError('Invalid character offset')
 name=data[base:base+32].split(b'\0')[0].decode('utf-8');hr=struct.unpack_from('<H',data,base+0x28)[0];gender=data[base+0x23b4b]
 if not name or not 1<=hr<=999 or gender>1:raise ValueError('Invalid character header')
 equipped=[data[base+0x10c+48*i:base+0x10c+48*i+44]for i in range(7)]
 weapon=equipped[0];bits,id=struct.unpack_from('<HH',weapon,4);kind=(bits&31)-7;level=((bits>>5)&31)+1
 if kind not in(0,1,2,3,4,6,7,8,9,10,11,12,13,14)or not id:raise ValueError('Unsupported equipped weapon')
 rows=[];charms=[];owned=[]
 for i in range(2000):
  record=data[base+0x62ee+i*36:base+0x62ee+(i+1)*36];tag,id=struct.unpack_from('<HH',record);tag&=31
  if tag==0:rows.append(record);continue
  if tag>24 or id==0:raise ValueError(f'Invalid equipment record {i+1}')
  rows.append(record)
  if tag<=5:owned.append(dict(box_index=i,slot=tag-1,native=id))
  if tag==6:
   trees=list(record[12:14]);points=list(struct.unpack_from('<bb',record,14));slots=record[16]
   if slots>3 or any(t>205 or(t==0 and p!=0)for t,p in zip(trees,points)):raise ValueError(f'Invalid charm {i+1}')
   charms.append(dict(box_index=i,slots=slots,trees=trees,points=points))
 return dict(name=name,hr=hr,gender=gender,weapon_kind=kind,weapon_native=struct.unpack_from('<H',weapon,6)[0],weapon_level=level,equipped=equipped,equipment=rows,charms=charms,owned=owned,save_sha256=hashlib.sha256(data).hexdigest())

def read(path,slot=0):
 path=Path(path);before=path.stat();data=path.read_bytes();after=path.stat()
 if (before.st_mtime_ns,before.st_size)!=(after.st_mtime_ns,after.st_size):raise ValueError('Game saved during import; retry')
 out=decode(data,slot);out.update(source=str(path.resolve()),modified_at=after.st_mtime);return out
