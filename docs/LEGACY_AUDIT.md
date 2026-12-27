# Аудит legacy/source

Читались все 18 .py, spec, README, requirements и текстовое ТЗ. Реестр ниже группирует связанные методы. Формат строки — функция, вход → выход, зависимость и алгоритм, границы. Классы данных и исключения включены вместе с потребителями.

## Запуск и ядро

| Функция | Вход → выход | Алгоритм, зависимости и границы |
|---|---|---|
| main.main | argv → код Qt | Windows AppUserModelID, QApplication, PNG, check_tools, MainWindow. При ToolsMissing модальное сообщение и 1 |
| core.__main__.main | файлы, -o/--out, --mode, --start, --info → stdout/stderr и код | argparse, UTF-8, probe, Plan и convert_file последовательно. Только сведения без записи, сбой инструмента 2, отдельные ошибки 1, успех 0 |
| tools.base_dir, tool_path, check_tools | имя → путь либо ToolsMissing | sys._MEIPASS в onefile или корень исходников, bin/*.exe. Проверяется наличие обоих файлов, не версия и не DLL |
| tools.run, popen | argv и timeout → CompletedProcess или Popen | subprocess, UTF-8 с заменой, CREATE_NO_WINDOW, трубы stdout/err. Долгий вызов без stdin, ошибки запуска у вызывающего |
| probe._fraction, _float | текст → положительное число либо None | Fraction и float, исключают N/A, нулевой знаменатель, неположительное |
| _rotation | поток → градусы | округлённая rotation из side_data_list, затем tags.rotate без учёта регистра, иначе 0 |
| pix_fmt_has_alpha, _gif_has_transparency | строка формата или GIF → bool | yuva/rgba/bgra/argb/abgr/gbrap/ya8/ya16, отдельно alpha_mode=1. GIF через ffmpeg alphaextract,signalstats,metadata, минимум YMIN <255, при сбое или пустоте предполагается альфа. Таймаут 60 с |
| probe.probe, VideoInfo.fps_float | путь → VideoInfo, fps → float | ffprobe JSON streams/format до 60 с. Первая video без attached_pic, поворот меняет стороны при 90 mod 180, длительность format затем stream, avg_frame_rate затем r_frame_rate, VFR при отклонении >1% от r. Учитывает любой звук, альфу, размер и контейнер. ProbeError при отсутствии видео, длительности, fps или ошибке чтения |
| target_size | w,h → пара | большая сторона 512, меньшая округляется через +0.5, минимум 1. В том числе увеличение и нечётные числа |
| encode.Plan.validate, output_duration, base_fps | план и VideoInfo → ошибка либо длительность и Fraction | first/start/speed, старт в [0,duration), остаток до 2.95 с, fps до 30 |
| build_args | VideoInfo, Plan, dst, CRF, fps → argv | путь к ffmpeg, -ss только для длинного start, VP9 принудительно libvpx, -map 0:v:0, speed через setpts, fps → Lanczos с сохранением пропорций. -t 2.95, без аудио, субтитров, данных и метаданных. WebM libvpx-vp9, -b:v 0, row-mt 1, yuva420p или yuv420p. Индекс карты может расходиться с анализом обложек |
| CancelToken.__init__, cancel, cancelled | Event → флаг | threading.Event разделяется с watcher, нет возобновления |
| run_ffmpeg, read_stderr, watch_cancel | argv, секунды, токен, callback → прогресс либо Cancelled/EncodeError | stderr последние 12 строк в deque, проверка каждые 0.1 с и kill, stdout out_time_us ограничивается 0..1. Приоритет отмены, хвост у ошибки |
| convert.output_path, check_writable | src и/или папка → путь либо текст | stem + _sticker.webm, _2 и далее. Проверка mkstemp с удалением. Нет папки или прав — предупреждение. Между exists и move есть гонка |
| fmt_fps | Fraction → строка | целое при расстоянии <0.01, иначе две цифры |
| convert_file, encode, part | src, папка, необязательные Plan, CancelToken, callbacks, VideoInfo → Result | проверка плана, временный каталог, CRF 30 затем двоичный поиск 15..63, размер ≤260000. Иначе следующая меньшая из 24,20. Прогресс (проходы+доля)/6 до .99. check_sticker перед move, finally rmtree. Result хранит путь, размер, CRF, fps и факт снижения, габариты. ConvertError несёт причину, лучший размер либо log_tail |
| verify.check_sticker | путь и need_alpha → список нарушений | повторный probe, WebM, VP9, большая сторона 512, ≤3 с, ≤30.01 fps, без звука, ≤262144 байт, ожидаемая альфа. Нечитаемый результат — отдельная ошибка |

## Окно и потоки

| Методы | Вход → эффект | Зависимости и границы |
|---|---|---|
| _video_paths, DropZone.__init__, set_hover | пути и callback → отфильтрованный список, подсветка | QFrame, только файлы mp4/mov/mkv/webm/avi/gif без учёта регистра |
| MainWindow.__init__ | QSettings → окно | 760×640, вертикальный список с прокруткой, выход, прогресс и кнопки. Ключ out_dir в StickerMaker/StickerMaker |
| dragEnterEvent, dragLeaveEvent, dropEvent, _add_dialog, add_files | URL или выбор Qt → строки | локальные пути, resolve для исключения дублей, старт анализа, скрытие открытия папки. При обработке ввод блокируется |
| _probed, _probe_failed, _remove_row | строка и результат → обновление | игнорирует удалённые строки, deleteLater, кнопки пересчитываются |
| _browse, _save_out_dir, _out_dir_for, _open_folder | поле или путь → выбранный каталог | QFileDialog от поля или папки первого файла, strip, пустая строка даёт родителя каждого входа, os.startfile последней успешной папки при наличии |
| _busy, _ready_rows, _update_buttons | поток и строки → доступность | только queued с корректным началом, при работе блок ввода, пустой список получает подпись |
| _start, _cancel | очередь → ConvertThread или предупреждение | проверяет все уникальные папки до запуска, снимок Job, блокирует опции, токен отмены |
| _file_started, _file_progress, _set_overall | строка и доля → проценты | общий прогресс с учётом числа законченных, шкала 0..1000 |
| _file_done, _file_failed, _file_finished, _file_cancelled, _thread_finished | Result/ошибка/отмена → статусы | КБ и сниженный fps, подсказка путь или хвост, отменённый возвращается в очередь, финальный счёт по всему списку DONE/ERROR, исключая UNREADABLE |
| closeEvent | закрытие → остановка | отмена и ожидание до 10 с, shutdown анализа, сохранение папки |
| file_row.num, FileRow.__init__, set_info, set_unreadable | путь, VideoInfo или сообщение → подписи | десятичная запятая, секунды, fps, альфа и размеры, удаление сигналом, при duration >2.95 выбор режима и поле начала с шагом .5 и одним знаком |
| plan, is_long, start_invalid, _validate | комбобокс, секунды → Plan, bool и подсветка | неверное начало обводится красным и пропускается |
| set_state, set_progress, set_editable | состояние, текст, tooltip, доля → вид | 6 состояний, цвет, проценты, блок удаления и опций |
| _mode_changed, _start_changed, _options_changed | сигнал → повторная очередь | поле только для start, DONE/ERROR сбрасываются, changed |
| Prober.__init__, submit, _run, shutdown | key,path → сигнал | ThreadPoolExecutor(2), перехват ProbeError и неожиданных ошибок, отмена ожидающих задач |
| ConvertThread.__init__, cancel, run | Job(key,src,out_dir,plan,info)[] → сигналы | один QThread, последовательная обработка, исключение не прерывает другие, отмена завершает очередь |

## Сопутствующие файлы

* core/limits — константы, оба __init__ — пояснения без инициализации. StickerMaker.spec._keep фильтрует библиотеки и плагины, Analysis → PYZ → EXE без консоли и UPX.
* tools/get_ffmpeg.main скачивает BtbN ZIP, извлекает bin без ffplay и лицензию, проверяет libvpx-vp9. Это сетевой шаг подготовки. В логике приложения явных запросов нет. FFmpeg собран с сетевыми протоколами.
* tools/make_icon.main через Pillow рисует градиент, лист и треугольник на 1024², уменьшает в PNG и семь размеров ICO.
* tests/make_samples.lavfi, ff, main генерируют H.264, поворот, GIF, шум, звук, альфу, VFR и битый файл. Нужен системный libx264. acceptance.check, sticker, main собирают результаты проверок ядра в очищаемой папке. ui_smoke.check, wait, ffmpeg_count, main проверяют окно offscreen через Qt и tasklist, меняют QSettings и очищают тестовый выход. Последние два сценария исходника не запускать на пользовательских данных.

