"""Preserve source detail for armor/charm glyphs instead of shrinking to 24px."""
from PIL import Image,ImageOps
NAMES=('icon_armor_head','icon_armor_body','icon_armor_arms','icon_armor_waist','icon_armor_legs','icon_talisman')
def prepare(key,image,default=24):
 size=40 if key in NAMES and default==24 else default
 im=ImageOps.contain(image.convert('RGBA'),(size,size),Image.Resampling.LANCZOS)
 canvas=Image.new('RGBA',(size,size));canvas.alpha_composite(im,((size-im.width)//2,(size-im.height)//2));return canvas

def rgb565(color):
 r=color&255;g=color>>8&255;b=color>>16&255
 return (color&0xff000000)|(r&248)|((g&252)<<8)|((b&248)<<16)

if __name__=='__main__':
 import re,ast
 from pathlib import Path
 root=Path(__file__).resolve().parents[1];p=root/'build/generated/ui_pixels.rs';text=p.read_text();ids=ast.literal_eval(re.search(r'ARMOR_ICONS:[^=]+=&(\[[^;]+\]);',text)[1]);ids.append(int(re.search(r'TALISMAN:usize=(\d+)',text)[1]));images={}
 for i,name in zip(ids,NAMES):images[i]=prepare(name,Image.open(root/'assets/ui-icons'/(name+'.png')))
 rows=text.splitlines();index=0;before=after=0
 for line_no,line in enumerate(rows):
  if not line.startswith('Sprite{'):continue
  size=float(re.search(r'size:([0-9.]+)',line)[1]);runs=ast.literal_eval(re.search(r'runs:&(\[.*\])},',line)[1]);before+=len(runs)
  if index in images:
   im=images[index];im.save(root/'build/ui-sprites'/f'{index}.png');size=im.width;runs=[]
   for y in range(im.height):
    for x in range(im.width):
     c=int.from_bytes(bytes(im.getpixel((x,y))),'little')
     if c>>24:runs.append((x,y,1,c))
  merged=[]
  for x,y,w,c in runs:
   c=rgb565(c)
   if merged and merged[-1][1]==y and merged[-1][0]+merged[-1][2]==x and merged[-1][3]==c:
    a,b,n,v=merged[-1];merged[-1]=(a,b,n+w,v)
   else:merged.append((x,y,w,c))
  after+=len(merged);rows[line_no]=f'Sprite{{size:{size:.1f},runs:&['+','.join(str(r).replace(' ','')for r in merged)+']},';index+=1
 p.write_text('\n'.join(rows)+'\n');print('Glyphs upgraded:',len(images),'sprite runs:',before,'->',after)
