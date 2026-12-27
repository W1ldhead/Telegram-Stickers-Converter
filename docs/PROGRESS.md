# Ход работы

0. Созданы копии и Git, проверены PE, хеш, toolchain. ENVIRONMENT.md, BINARIES.sha256, AGENTS.md и .gitignore. Подтверждена упаковка PyInstaller. Следом аудит Python.
1. Изучены core, ui, main, CLI, сборка, утилиты и тесты. LEGACY_AUDIT.md. Старый проект не содержит медиабиблиотек. Следом извлечение из EXE.
2. scripts/extract.py дал исполнимые pyc, dis и оригинальные медиакомпоненты. Восстановлены фото и kind, проверены команды двух JPEG. Запущены fixtures.py и reference.py. Следом формализация и Rust.

3–4. SPECIFICATION, FEATURE_PARITY, REVERSE_ENGINEERING и ARCHITECTURE зафиксировали контракт, границы подтверждений и выбор eframe. Cargo fetch и сжатие оригинальных компонентов прошли. Следом реализация ядра и сравнительный прогон.
