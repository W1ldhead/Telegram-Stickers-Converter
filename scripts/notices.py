"""Collect notices from local Cargo sources. No project data leaves this machine."""
import subprocess,json
from pathlib import Path
root=Path(__file__).resolve().parents[1]
dist=root/'dist/licenses'
dist.mkdir(exist_ok=True,parents=True)
packages=json.loads(subprocess.check_output(['cargo','metadata','--format-version','1','--offline','--locked','--filter-platform','x86_64-pc-windows-msvc'],cwd=root/'rust'))['packages']
with (dist/'Rust.txt').open('w',encoding='utf8') as fp:
    for p in packages:
        if p['source'] is None:continue
        d=Path(p['manifest_path']).parent
        print(p['name'],p['version'],p['license'],p['repository'] or '',file=fp)
        paths=[f for f in d.iterdir() if f.name.lower().startswith(('license','copying','notice','licence')) and f.is_file()]
        if p['name']=='epaint_default_fonts':paths.extend((d/'fonts').glob('*.txt'))
        if not paths:print('Metadata only:',p['name'])
        for f in sorted(paths):
            print(f.name,f.read_text(encoding='utf8',errors='replace'),sep='\n',file=fp)
        print('='*72,file=fp)

