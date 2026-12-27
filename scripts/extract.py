"""Offline, CPython 3.13 + PyInstaller. Run from repository root."""
import dis,marshal,hashlib,types,importlib.util,sys
from pathlib import Path
from PyInstaller.archive.readers import CArchiveReader
assert sys.version_info[:2]==(3,13)
exe=Path('legacy/binary/StickerMaker.exe')
assert hashlib.sha256(exe.read_bytes()).hexdigest()=='bab0df95ea9dd4516cdee4cfa90ca65649a17244e0d2b279ee31ea60ea52609b'
a=CArchiveReader(str(exe))
out=Path('research/extracted')
logs=Path('research/analysis')
logs.mkdir(parents=True,exist_ok=True)
for f in [p for p in a.toc if p.startswith('bin\\')] + [r'assets\icon.png',r'licenses\FFmpeg-LGPL.txt']:
    p=out/f
    p.parent.mkdir(parents=True,exist_ok=True)
    p.write_bytes(a.extract(f))
    print(f,p.stat().st_size,hashlib.sha256(p.read_bytes()).hexdigest())
z=a.open_embedded_archive('PYZ.pyz')
def signature(c):
    return (c.co_code,c.co_names,c.co_varnames,c.co_freevars,c.co_cellvars,c.co_argcount,c.co_flags,tuple(signature(i) if isinstance(i,types.CodeType) else i for i in c.co_consts))
def funcs(c):
    for i in c.co_consts:
        if isinstance(i,types.CodeType):
            yield i.co_qualname,i
            yield from funcs(i)
for name in ['main']+[n for n in z.toc if n.split('.')[0] in ('ui','core')]:
    c=marshal.loads(a.extract('main')) if name=='main' else z.extract(name)
    p=Path(name.replace('.','/'))
    if name in ('ui','core'):p=p/'__init__'
    src=Path('legacy/source')/p.with_suffix('.py')
    old=compile(src.read_bytes(),str(src),'exec')
    dest=out/p.with_suffix('.pyc')
    dest.parent.mkdir(exist_ok=True,parents=True)
    dest.write_bytes(importlib.util.MAGIC_NUMBER+b'\0'*12+marshal.dumps(c))
    with (logs/(name+'.dis')).open('w',encoding='utf8') as fp:
        dis.dis(c,file=fp)
    prev=dict(funcs(old))
    print(name,signature(c)==signature(old))
    for n,v in funcs(c):
        if n not in prev or signature(v)!=signature(prev[n]):
            print(' + ' if n not in prev else ' * ',n,v.co_varnames[:v.co_argcount],[x for x in v.co_consts if not isinstance(x,types.CodeType)])
    print('removed',prev.keys()-dict(funcs(c)).keys()) if prev.keys()-dict(funcs(c)).keys() else None


