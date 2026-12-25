import statistics,random,json,subprocess,pathlib
rng=random.Random(9264)
results={str(i):dict(a=[],f=[]) for i in range(5)}
for trial in range(40):
    order=['a','f']
    rng.shuffle(order)
    for name in order:
        records=subprocess.check_output(['./window-'+name],text=True).splitlines()
        assert len(records)==480
        for scene in results:
            selected=[list(map(int,r.split())) for r in records if r.split()[0]==scene]
            assert len(selected)==96
            counts={r[2] for r in selected}
            if int(scene)<3:
                assert len(counts)>1
            results[scene][name].append(statistics.mean(r[3] for r in selected)/1000)
    pathlib.Path("window-pair.json").write_text(json.dumps(results,indent=2))
