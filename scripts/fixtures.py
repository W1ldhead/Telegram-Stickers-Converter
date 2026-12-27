"""Generate independent inputs. Use only in research/."""
from pathlib import Path
import subprocess,sys,shutil
from PIL import Image,ImageDraw
root=Path(__file__).resolve().parents[1]
d=root/'research/inputs'
d.mkdir(exist_ok=True,parents=True)
subprocess.run([sys.executable,str(root/'legacy/source/tests/make_samples.py')],check=True)
for f in (root/'legacy/source/tests/samples').rglob('*.*'):
    shutil.copyfile(f,d/f.name)
for f in (root/'research/samples').glob('*.jpg'):
    shutil.copyfile(f,d/f.name)
im=Image.new('RGBA',(193,87),(0,0,0,0))
draw=ImageDraw.Draw(im)
draw.ellipse((2,2,85,85),fill=(234,65,57,128))
draw.rectangle((92,10,175,62),fill=(38,94,59,255))
im.save(d/'Тест [альфа] 50% (1).PNG')
im.save(d/'wide.webp',lossless=True)
im.convert('RGB').resize((17,17)).save(d/'tiny.bmp')
im.convert('L').resize((2048,3072)).save(d/'grey.png')
ex=Image.Exif()
ex[274]=6
im.convert('RGB').save(d/'rotation.jpeg',exif=ex)
im.convert('RGB').convert('CMYK').save(d/'cmyk.jpg')
im.save(d/'animated.webp',save_all=True,append_images=[im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)],duration=80,loop=0)
(d/'unsupported.txt').write_text('not a video')
(d/'empty.jpg').write_bytes(b'')
for ext in ('avi','mkv'):
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','lavfi','-i','testsrc2=s=160x96:r=24000/1001:d=0.5','-c:v','mpeg4',str(d/('fraction.'+ext))],check=True)

