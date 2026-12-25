import statistics,json,sys
for file in sys.argv[1:]:
    for k,r in json.load(open(file)).items():
        a,b=[v for v in r.values() if isinstance(v,list)]
        diff=[(y/x-1)*100 for x,y in zip(a,b)]
        print(file,k,round(statistics.median(a),2),round(statistics.median(b),2),round(statistics.median(diff),1),sum(d<0 for d in diff),len(diff))
