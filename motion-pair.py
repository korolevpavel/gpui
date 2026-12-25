import subprocess, random, json, statistics, pathlib
rng=random.Random(3774)
values={}
for i in range(100):
    order=['a','f']
    rng.shuffle(order)
    for name in order:
        rows=subprocess.check_output(['./motion-'+name],text=True).splitlines()
        assert len(rows)==12
        for line in rows:
            side,scene,opaque,micros,checksum=map(int,line.split())
            key=f'{scene}-{opaque}'
            result=values.setdefault(key,dict(a=[],f=[],checksum=checksum))
            assert result['checksum']==checksum
            result[name].append(micros/48)
    pathlib.Path('motion-pair.json').write_text(json.dumps(values,indent=2))
for k,r in sorted(values.items()):
    a,b=map(statistics.median,[r['a'],r['f']])
    print(k,round(a,2),round(b,2),round(100*(b/a-1),1),sum(b<a for a,b in zip(r['a'],r['f'])))
