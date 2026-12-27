"""Verify local originals, PE resources and the complete embedded payload. Requires pefile."""
import gzip,hashlib,pefile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
def sha(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
original=root/'latest-build/StickerMaker.exe'
assert sha(original)=='bab0df95ea9dd4516cdee4cfa90ca65649a17244e0d2b279ee31ea60ea52609b'
for source,copy in [('latest-build','legacy/binary'),('old-source/Telegram-Stickers-Converter-main','legacy/source'),('samples','research/samples'),('screenshots','research/screenshots')]:
    orig=root/source
    paths=[p for p in orig.rglob('*') if p.is_file()]
    for p in paths:assert sha(p)==sha(root/copy/p.relative_to(orig)),p
    print(source,len(paths),'match')
def imports(path):
    with pefile.PE(str(path),fast_load=True) as pe:
        pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_IMPORT']])
        assert pe.FILE_HEADER.Machine==0x8664
        return {x.dll.decode().lower() for x in pe.DIRECTORY_ENTRY_IMPORT}
def icons(path):
    with pefile.PE(str(path),fast_load=True) as pe:
        pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_RESOURCE']])
        assert pe.OPTIONAL_HEADER.Subsystem==2
        group=next(r for r in pe.DIRECTORY_ENTRY_RESOURCE.entries if r.id==3)
        return {pe.get_data(i.OffsetToData,i.Size) for item in group.directory.entries for entry in item.directory.entries for i in [entry.data.struct]}
exe=root/'dist/StickerMaker.exe'
assert sha(exe)==sha(root/'rust/target/release/StickerMaker.exe')
assert icons(exe)==icons(root/'legacy/binary/StickerMaker.exe')
print('Icon variants',len(icons(exe)))
bin=root/'research/extracted/bin'
deps=set()
data=exe.read_bytes()
for line in (root/'docs/BINARIES.sha256').read_text().splitlines():
    expected,name=line.split()
    assert sha(bin/name)==expected.lower()
    packed=(root/'rust/assets/bin'/(name+'.gz')).read_bytes()
    assert packed in data
    assert hashlib.sha256(gzip.decompress(packed)).hexdigest()==expected.lower()
    deps.update(imports(bin/name))
print('Media imports',sorted(deps))
print('GUI imports',sorted(imports(exe)))
print('SHA256',sha(exe),'bytes',len(data))
assert not any(n.startswith(('python','vcruntime','qt6','msvcp140')) for n in deps|imports(exe))


