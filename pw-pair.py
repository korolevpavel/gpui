import statistics,random,json,subprocess,pathlib
rng=random.Random(1956)
results={str(i):dict(a=[],f=[]) for i in range(6)}
for trial in range(32):
    order=['a','f']
    rng.shuffle(order)
    for name in order:
        records=subprocess.check_output(['./pw-'+name],text=True).splitlines()
        assert len(records)==288
        for scene in results:
            selected=[list(map(int,r.split())) for r in records if r.split()[0]==scene]
            assert len(selected)==48
            results[scene][name].append(statistics.mean(r[3] for r in selected)/1000)
    pathlib.Path("pw-pair.json").write_text(json.dumps(results,indent=2))
