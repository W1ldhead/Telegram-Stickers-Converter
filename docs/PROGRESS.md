# Ход работы

0. Созданы копии и Git, проверены PE, хеш, toolchain. ENVIRONMENT.md, BINARIES.sha256, AGENTS.md и .gitignore. Подтверждена упаковка PyInstaller. Следом аудит Python.
1. Изучены core, ui, main, CLI, сборка, утилиты и тесты. LEGACY_AUDIT.md. Старый проект не содержит медиабиблиотек. Следом извлечение из EXE.
2. scripts/extract.py дал исполнимые pyc, dis и оригинальные медиакомпоненты. Восстановлены фото и kind, проверены команды двух JPEG. Запущены fixtures.py и reference.py. Следом формализация и Rust.

3–4. SPECIFICATION, FEATURE_PARITY, REVERSE_ENGINEERING и ARCHITECTURE зафиксировали контракт, границы подтверждений и выбор eframe. Cargo fetch и сжатие оригинальных компонентов прошли. Следом реализация ядра и сравнительный прогон.
5. Ядро rust/src/{lib,process,probe,encode,convert}.rs и examples/core.rs. Пять unit-тестов успешно. Первый запуск компиляции до записи модулей дал E0583, затем check и сборка примера прошли. Сравнение scripts/compare.py golden candidate завершилось 54/54. 46 выходов, 2138 кадров совпали, обе пары образцов совпали. Сеть у входных протоколов ограничена file,pipe. Следом GUI и измерения.
