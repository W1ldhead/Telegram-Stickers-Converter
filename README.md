# StickerMaker для Windows x64

Ветка main содержит исходники версии на Rust. [Предыдущая версия на Python](https://github.com/W1ldhead/Telegram-Stickers-Converter/tree/41a47f437aa4a3ecc0b3a24ca0e3e3a578710e52) сохранена в истории. Для сборки после клонирования сначала подготовьте [компоненты FFmpeg](#ffmpeg). Готовая программа после сборки — **dist/StickerMaker.exe**. Можно перенести один EXE и открыть двойным щелчком. Python, отдельный FFmpeg и настройка PATH для запуска не нужны. При первом добавлении файла программа распакует медиакомпоненты во временную папку, потребуется около 160 МиБ плюс место для пробных кодирований. При штатном выходе папка удаляется. Для интерфейса нужен графический драйвер с OpenGL.

1. Перетащите файлы в окно или нажмите «Добавить файлы». В пустом окне для выбора файлов можно нажать в любом месте пунктирной области. После загрузки здесь появится очередь.
2. Выберите «Стикер (512 px)» или «Эмодзи (100×100)». Для длинного видео выберите начало или ускорение. По умолчанию берётся первый фрагмент.
3. Проверьте папку сохранения. Программа читает прежние настройки StickerMaker. Очистите поле, чтобы каждый результат сохранялся рядом с исходником.
4. Нажмите «Конвертировать». При совпадении имён появятся _2, _3 и далее. Переключение вида возвращает готовые строки в очередь. Во время работы кнопка запуска меняется на «Отмена». Уже готовые файлы сохраняются. После завершения доступна кнопка «Открыть папку».

## Сборка

Команды ниже предполагают, что компоненты FFmpeg подготовлены. PowerShell из корня проекта, stable Rust MSVC x64 (проверено 1.100.1), Visual Studio Build Tools с C++ и Windows SDK.

~~~powershell
Set-Location rust
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
~~~

Получится rust/target/release/StickerMaker.exe. Из корня **./scripts/release.ps1** дополнительно копирует проверенную сборку в dist и собирает доступные лицензии с помощью Python. Для первой загрузки зависимостей Rust требуется crates.io. В подготовленной среде можно использовать --offline.

## FFmpeg

В Git нет EXE, DLL, пользовательских файлов и результатов разбора приложения. Для точного воспроизведения сборки нужны девять файлов из [контрольного списка](docs/BINARIES.sha256). Поместите их в research/extracted/bin и запустите в корне проекта команду PowerShell **./scripts/prepare.ps1**. После этого доступны команды Cargo выше. Для release.ps1 также нужен файл research/extracted/licenses/FFmpeg-LGPL.txt.

Для самостоятельной сборки с другой версией можно использовать [BtbN FFmpeg 8.1 win64 LGPL shared](https://github.com/BtbN/FFmpeg-Builds/releases) с libvpx-vp9. Проверьте происхождение архива и совпадение имён девяти файлов. Скопируйте их из bin архива в research/extracted/bin. После проверки замените контрольные суммы только в локальной копии проекта и заново выполните подготовку. Поведение с другой сборкой FFmpeg требует повторной проверки.

~~~powershell
$manifest = foreach ($line in Get-Content docs/BINARIES.sha256) {
    $name = ($line -split '  ')[1]
    $hash = Get-FileHash -LiteralPath "research/extracted/bin/$name" -ErrorAction Stop
    "$($hash.Hash)  $name"
}
$manifest | Set-Content docs/BINARIES.sha256 -Encoding ascii
./scripts/prepare.ps1
~~~

## Восстановление локальных материалов из оригинального EXE

Сами бинарники и старые исходники не хранятся в Git. Поместите предоставленные каталоги рядом с README. Следующие команды нужны только на новом рабочем месте. Требуются CPython 3.13 и PyInstaller 6.22.3 для чтения архива. Либо перенесите уже подготовленные research/extracted/bin и research/extracted/licenses, затем запустите prepare.ps1. Файлы сверяются с docs/BINARIES.sha256.

~~~powershell
New-Item -ItemType Directory legacy,research -Force
Copy-Item old-source/Telegram-Stickers-Converter-main legacy/source -Recurse
Copy-Item latest-build legacy/binary -Recurse
Copy-Item samples research/samples -Recurse
Copy-Item screenshots research/screenshots -Recurse
$env:PYTHONUTF8=1
python scripts/extract.py
./scripts/prepare.ps1
./scripts/release.ps1
~~~

## Консоль и тесты

В каталоге rust можно запустить пример ядра. Он использует research/extracted/bin. Поддержаны --info, -o/--out, --mode first|start|speed, --start в секундах, --emoji. Обычный EXE запускает окно.

~~~powershell
cargo run --release --example core -- --info "../research/inputs/anim.gif"
cargo run --release --example core -- "../research/inputs/anim.gif" --emoji -o "../research"
~~~

В [отчёте](docs/TEST_REPORT.md) описаны тесты и ограничения. [Матрица](docs/FEATURE_PARITY.md), [измерения](docs/BENCHMARKS.md), [архитектура](docs/ARCHITECTURE.md), [исследование EXE](docs/REVERSE_ENGINEERING.md), [журнал](docs/PROGRESS.md). Для работы с проектом см. AGENTS.md.

Код StickerMaker под MIT. В dist/licenses собраны уведомления и лицензии. Готовые бинарные файлы в Git не включены. Перед распространением проверьте комплект соответствующих исходников и уведомлений FFmpeg и зависимостей.
