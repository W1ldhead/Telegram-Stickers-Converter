"""Alternate separate process runs with the same extracted tools, without GUI."""
import subprocess,time,sys,json,statistics,tempfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
r=root/'research'
if len(sys.argv)>1:
    sys.path.insert(0,str(r/'extracted'))
    from core.convert import convert_file
    from core.encode import Plan
    convert_file(sys.argv[1],sys.argv[2],Plan(kind='emoji'))
else:
    data=[]
    for name in ['photo_2025-05-16_22-45-12.jpg','anim.gif']:
        src=r/'inputs'/name
        for n in range(4):
            for who in (['python','rust'] if n%2==0 else ['rust','python']):
                with tempfile.TemporaryDirectory(dir=r) as d:
                    cmd=[sys.executable,__file__,src,d] if who=='python' else [root/'rust/target/release/examples/core.exe',src,'-o',d,'--emoji']
                    start=time.perf_counter()
                    subprocess.run(cmd,check=True,stdout=subprocess.DEVNULL,timeout=120)
                    elapsed=time.perf_counter()-start
                    f=Path(d)/(src.stem+'_emoji.webm')
                    assert f.stat().st_size==(r/'golden'/f.name).stat().st_size
                    data.append(dict(name=name,who=who,n=n,seconds=round(elapsed,4)))
                    (r/'analysis/bench.json').write_text(json.dumps(data,indent=2))
        for who in ['python','rust']:
            times=[x['seconds'] for x in data if x['name']==name and x['who']==who]
            print(name,who,times,statistics.median(times))

