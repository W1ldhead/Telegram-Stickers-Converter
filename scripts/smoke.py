"""Launch only the specified workspace executable. Inspect its own top-level window."""
import ctypes as c,os,time,subprocess,sys,json,tempfile
from pathlib import Path
from ctypes import wintypes as w
from PIL import ImageGrab
u=c.WinDLL('user32')
k=c.WinDLL('kernel32')
ps=c.WinDLL('psapi')
u.SetProcessDPIAware()
k.OpenProcess.restype=w.HANDLE
k.CloseHandle.argtypes=[w.HANDLE]
root=Path(__file__).resolve().parents[1]
def inspect(pid):
    h=k.OpenProcess(0x410,False,pid)
    if not h:return None,0
    try:
        name=c.create_unicode_buffer(32768)
        k.QueryFullProcessImageNameW(w.HANDLE(h),0,name,c.byref(w.DWORD(len(name))))
        data=(c.c_size_t*10)()
        ps.GetProcessMemoryInfo(w.HANDLE(h),c.byref(data),c.sizeof(data))
        return Path(name.value),data[2]
    finally:k.CloseHandle(h)
def test(exe,ident):
    assert exe in [root/'dist/StickerMaker.exe',root/'legacy/binary/StickerMaker.exe',root/'rust/target/release/StickerMaker.exe']
    windows=[]
    @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def visit(hwnd,_):
        if u.IsWindowVisible(hwnd):
            title=c.create_unicode_buffer(256)
            u.GetWindowTextW(hwnd,title,256)
            if title.value.startswith("StickerMaker"):
                pid=w.DWORD()
                u.GetWindowThreadProcessId(hwnd,c.byref(pid))
                if inspect(pid.value)[0]==exe:windows.append((hwnd,pid.value,title.value))
        return True
    u.EnumWindows(visit,0)
    assert not windows,'Already running'
    with tempfile.TemporaryDirectory(dir=root/'research') as tmp:
        env=dict(os.environ,TEMP=tmp,TMP=tmp,PATH=os.path.join(os.environ['WINDIR'],'System32'))
        start=time.perf_counter()
        proc=subprocess.Popen([exe],cwd=tmp,env=env)
        while time.perf_counter()-start<45 and proc.poll() is None:
            u.EnumWindows(visit,0)
            if windows:break
            time.sleep(.01)
        assert windows,(proc.poll(),'No window')
        elapsed=time.perf_counter()-start
        hwnd,pid,title=windows[0]
        try:
            time.sleep(3)
            ram=sum(inspect(p)[1] for p in {pid,proc.pid})
            if not ident.endswith('noscreen'):
                ImageGrab.grab(window=hwnd).save(root/f'research/analysis/{ident}.png')
        finally:
            u.PostMessageW(hwnd,0x10,0,0)
            code=proc.wait(timeout=20)
        result=dict(id=ident,seconds=round(elapsed,4),ram=ram,title=title,exit=code,size=exe.stat().st_size,
                    leftovers=[p.name for p in Path(tmp).iterdir()])
        print(result,flush=True)
        with (root/'research/analysis/startup.jsonl').open('a',encoding='utf8') as fp:
            fp.write(json.dumps(result,ensure_ascii=False)+'\n')
        assert code==0 and 'эмодзи' in title
for a in sys.argv[1:]:
    name,label=a.split('=')
    test(root/name/'StickerMaker.exe',label)

