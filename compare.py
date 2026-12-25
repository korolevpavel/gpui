from pathlib import Path
from statistics import median
import subprocess
samples={}
expected={}
for k in range(12):
 for tag in (['base','head'] if k%2==0 else ['head','base']):
  result=subprocess.run(['/tmp/kor-rail-'+tag],text=True,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,check=True)
  for line in result.stdout.splitlines():
   side,n,cycle,t,pixels=map(int,line.split())
   key=(side,n,cycle)
   assert expected.setdefault(key,pixels)==pixels
   samples.setdefault(key,dict(base=[],head=[]))[tag].append(t)
for key,d in samples.items():
 b,h=[median(d[t]) for t in ['base','head']]
 print('frame',*key,'before/after us',round(b/160,2),round(h/160,2),'change',round((h/b-1)*100,1),'%')
