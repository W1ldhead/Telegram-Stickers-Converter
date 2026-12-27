"""Replay every reference job and compare metadata, timestamps and all decoded RGBA pixels."""
import subprocess,json,time,sys,hashlib
from pathlib import Path
root=Path(__file__).resolve().parents[1]
r=root/'research'
exe=root/'rust/target/release/examples/core.exe'
ff=r/'extracted/bin/ffmpeg.exe'
probe=ff.with_name('ffprobe.exe')
gold=r/sys.argv[1]
out=r/sys.argv[2]
out.mkdir(exist_ok='--check' in sys.argv)
def read(args):
    return subprocess.check_output(args,timeout=90)
def frames(f):
    m=json.loads(read([probe,'-v','error','-show_entries','stream=codec_name,width,height,r_frame_rate,avg_frame_rate:stream_tags=alpha_mode:frame=pts_time,duration_time:format=duration,format_name','-of','json',f]))
    b=read([ff,'-v','error','-c:v','libvpx-vp9','-i',f,'-fps_mode','passthrough','-pix_fmt','rgba','-f','rawvideo','-'])
    s=m['streams'][0]
    assert len(b)==s['width']*s['height']*4*len(m['frames'])>0
    return m,hashlib.sha256(b).hexdigest(),(min(b[3::4]),max(b[3::4]))
results=[]
for row in json.loads((gold/'results.json').read_text(encoding='utf8')):
    if '--samples' in sys.argv and not (r/'samples'/row.get('output','')).is_file():continue
    src=r/'inputs'/row['file']
    cmd=[exe,src,'-o',out,'--mode',row['mode'],'--start',str(row['start'])]
    if row['kind']=='emoji':cmd+=['--emoji']
    t=time.perf_counter()
    if '--check' not in sys.argv:
        a=subprocess.run(cmd,capture_output=True,encoding='utf8',timeout=200)
        row['rust_seconds']=round(time.perf_counter()-t,4)
        row['message']=a.stderr.strip()
        row['ok']=a.returncode==int('error' in row) and row['message']==row.get('error','')
        if 'crf' in row:row['ok'] &= f"(CRF {row['crf']})" in a.stdout
    else:row['ok']=True
    if 'output' in row:
        f=out/row['output']
        if not f.exists():row['ok']=False
        else:
            left=frames(gold/f.name)
            right=frames(f)
            row.update(rust_size=f.stat().st_size,frames=len(right[0]['frames']),rgba=right[1],range=right[2],timing=left[0]==right[0],exact=left[1]==right[1])
            row['ok'] &= left==right
            sample=r/'samples'/f.name
            if sample.exists():
                row['sample']=frames(sample)==right
                row['ok'] &= row['sample']
    results.append(row)
    print(len(results),row['file'],row['kind'],row['ok'],flush=True)
    (out/'comparison.json').write_text(json.dumps(results,ensure_ascii=False,indent=2),encoding='utf8')
assert len(results)==(2 if '--samples' in sys.argv else len(json.loads((gold/'results.json').read_text(encoding='utf8'))))
sys.exit(int(not all(x['ok'] for x in results)))


