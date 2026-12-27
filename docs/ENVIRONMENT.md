# Среда и исходные данные

Исследование 27.12.2026, Windows x64, PowerShell. В корне найдены один EXE, старый проект Telegram-Stickers-Converter-main (18 Python-файлов, MIT, спецификация, ресурсы, тесты), две пары JPG/WebM и два снимка окна. Копии в legacy/source, legacy/binary, research/samples и research/screenshots. В исходниках нет bin.

Оригинал latest-build/StickerMaker.exe, 92 490 149 байт, SHA-256 BAB0DF95EA9DD4516CDEE4CFA90CA65649A17244E0D2B279EE31EA60EA52609B. scripts/extract.py проверяет тот же хеш на копии. Внешних DLL у оригинала в каталоге нет. Хеши вложенных компонентов см. docs/BINARIES.sha256.

PE32+ AMD64 0x8664, GUI subsystem 2. Секции .text, .rdata, .data, .pdata, .fptable, .rsrc, .reloc. Импорты загрузчика USER32, COMCTL32, KERNEL32, ADVAPI32, GDI32. Семь изображений значка, группа и манифест. Формат подтверждён разбором CArchive (60 записей), pyiboot01_bootstrap, PYZ.pyz и pyi_rth_pyside6. Это PyInstaller onefile, что исключает гипотезы о чистых Nuitka, py2exe, cx_Freeze. Версию упаковщика по старому spec не приписываем новому EXE.

Внутри python313.dll и совместимый байткод CPython 3.13, Qt6 Core/Gui/Widgets, PySide6, shiboken6, qwindows, qmodernwindowsstyle, PNG, лицензия и FFmpeg n8.1.3-14-g330caae0c1-20261007 shared x64 с libvpx, ffprobe и семью DLL. В старом requirements PySide6 6.12.0, PyInstaller 6.22.3, Pillow 12.3.0 только для иконки. Локально python.exe 3.13.12 (py launcher не видит установку), pefile 2024.8.26, PyInstaller 6.22.3, Pillow 13.0.0. Генератор тестов использует системный FFmpeg с libx264.

rustc 1.100.1, Cargo 1.100.1, stable-x86_64-pc-windows-msvc, VS 18 Build Tools MSVC 14.52.37025 Hostx64/x64, Git. Локальный Git инициализирован без удалённого репозитория.


## Выпуск

dist/StickerMaker.exe, 77 809 664 байта, SHA-256 FBABF7B79FBC0AA76C04863EECA51532D0302C7B02CBD5FA395EE3AA96BC35EE. GUI AMD64, встроенный значок с семью исходными изображениями. Статический MSVC CRT. Импорты GUI перечислены в research/analysis/ui-pecheck.log. В составе комплектных медиафайлов используются системные библиотеки Windows и UCRT. Программный рендерер в дистрибутив не добавлялся.
