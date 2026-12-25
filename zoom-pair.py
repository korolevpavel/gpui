import statistics,random,json,subprocess,pathlib
rng=random.Random(1956)
results={str(i):dict(a=[],f=[]) for i in range(8)}
for trial in range(60):
    order=['a','f']
    rng.shuffle(order)
    for name in order:
        records=subprocess.check_output(['./zoom-'+name],text=True).splitlines()
        assert len(records)==192
        for scene in results:
            selected=[list(map(int,r.split())) for r in records if r.split()[0]==scene]
            assert len(selected)==24
            results[scene][name].append(statistics.mean(r[3] for r in selected)/1000)
    pathlib.Path("zoom-pair.json").write_text(json.dumps(results,indent=2))
