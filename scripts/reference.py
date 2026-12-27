"""Run the extracted application core with its own tools in a fresh directory."""
import sys,json,time
from pathlib import Path
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/'research/extracted'))
from core.probe import probe
from core.convert import convert_file
from core.encode import Plan
out=root/'research'/sys.argv[1]
out.mkdir()
rows=[]
for f in sorted((root/'research/inputs').iterdir()):
    if f.suffix=='.txt':continue
    for kind in ('emoji','sticker'):
        for mode,start in ([('first',0),('start',8.5),('speed',0),('start',10)] if f.name=='hd_10s_audio.mp4' else [('first',0)]):
            row=dict(file=f.name,kind=kind,mode=mode,start=start)
            t=time.perf_counter()
            try:
                info=probe(f)
                row.update(dims=[info.width,info.height],duration=info.duration,fps=str(info.fps),alpha=info.has_alpha,rotation=info.rotation)
                r=convert_file(f,out,Plan(mode,start,kind),info=info)
                row.update(output=r.path.name,size=r.size,crf=r.crf,rate=str(r.fps))
            except Exception as e:
                row.update(error=str(e),tail=getattr(e,'log_tail',''))
            row['seconds']=round(time.perf_counter()-t,4)
            rows.append(row)
            print(row,flush=True)
            (out/'results.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf8')

