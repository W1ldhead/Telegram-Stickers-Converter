# Ход работы

0. Созданы копии и Git, проверены PE, хеш, toolchain. ENVIRONMENT.md, BINARIES.sha256, AGENTS.md и .gitignore. Подтверждена упаковка PyInstaller. Следом аудит Python.
1. Изучены core, ui, main, CLI, сборка, утилиты и тесты. LEGACY_AUDIT.md. Старый проект не содержит медиабиблиотек. Следом извлечение из EXE.
2. scripts/extract.py дал исполнимые pyc, dis и оригинальные медиакомпоненты. Восстановлены фото и kind, проверены команды двух JPEG. Запущены fixtures.py и reference.py. Следом формализация и Rust.

3–4. SPECIFICATION, FEATURE_PARITY, REVERSE_ENGINEERING и ARCHITECTURE зафиксировали контракт, границы подтверждений и выбор eframe. Cargo fetch и сжатие оригинальных компонентов прошли. Следом реализация ядра и сравнительный прогон.
5. Ядро rust/src/{lib,process,probe,encode,convert}.rs и examples/core.rs. Пять unit-тестов успешно. Первый запуск компиляции до записи модулей дал E0583, затем check и сборка примера прошли. Сравнение scripts/compare.py golden candidate завершилось 54/54. 46 выходов, 2138 кадров совпали, обе пары образцов совпали. Сеть у входных протоколов ограничена file,pipe. Следом GUI и измерения.
5–6. GUI в rust/src/main.rs, row.rs, jobs.rs, settings.rs, bundle.rs. ui_tests.rs и tests/pipeline.rs вместе с unit дали 8/8. Реальные окна Qt и egui проверены запуском и снимками. Исправлен отступ, в тест добавлена перерисовка между событиями; исправлена передача разделителя Clippy в PowerShell. Данные в GOLDEN.csv, границы в TEST_REPORT и FEATURE_PARITY. Следом статическая линковка CRT и повторный smoke.
7. bench.py замерил четыре пары запусков для каждого из фото и GIF. Память первого варианта в покое выросла при немедленной распаковке, поэтому распаковка перенесена на первое добавление. Thin LTO, s, strip и одна единица генерации снизили размер тестовой сборки. Первичная проверка PE обнаружила VCRUNTIME140.dll. Следом проверка результата +crt-static.
