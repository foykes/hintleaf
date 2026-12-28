# Hintleaf

A shortcut reference for the app you're using. Hold Command on Mac, find a command, release to get back to work. A separate window supports search. Planned targets are macOS, Windows and Linux.

**Current stage · 0.0.1 prototype.** The Rust gesture engine, metadata parsers, profile CLI and offline browser demo work on sample data. Native foreground detection, system shortcuts and desktop panels are still to be implemented. No installer is available. See the [implementation sequence](prompts/README.md) and [test plan](docs/QA.ru.md).

![Hintleaf profile viewer showing the Photoshop example in Russian](docs/preview.png)

## Что это за проект

Открытая альтернатива CheatSheet для macOS, Windows и Linux. В быстром режиме подсказка должна показывать команды текущей программы и оставлять рабочее окно активным. В режиме поиска можно ввести название или сочетание. Для каждой команды будет видно, получена ли она из меню, личного импорта или справочного профиля.

**Статус.** В этом репозитории есть работающий прототип логики и интерфейса. Он не отслеживает приложения и глобальные нажатия. Сейчас программу и ОС выбирают вручную. Планируемые механизмы различаются.

| Среда | Вызов | Откуда появятся команды |
| --- | --- | --- |
| macOS 14+ | Удержание ⌘, отпускание скрывает панель | Accessibility |
| Windows 11 | Выбранное сочетание открывает и закрывает панель | UI Automation, классические меню Win32 |
| Linux X11 | Сочетание через портал при наличии | AT-SPI и определение окна через EWMH |
| Linux Wayland | Сочетание и поверхность без фокуса при поддержке среды | AT-SPI и доступные интерфейсы композитора |

На всех платформах останется ручной режим. Приложения сами решают, какие команды доступны для чтения. Сочетания внутри веб-страниц и нестандартных панелей могут отсутствовать.

## Quick start

Rust 1.85.1, Cargo and the default linker for your system. No external Rust dependencies.

```sh
cargo test --locked --workspace
cargo run --locked -- photoshop mac Cmd+J
cargo run --locked -- photoshop windows Ctrl+J
cargo run --locked -- firefox linux
cargo run --locked -- vscode linux Zen
```

Консольная команда принимает ключ программы, ОС и необязательный запрос. Названия в [примерах](profiles/README.md) русские. Пустая выдача имеет код завершения 1. Запуск без параметров показывает справку.

## Preview

Install the WebAssembly target once. Build the offline prototype with Python 3.9+ using the standard library.

```sh
rustup target add wasm32-unknown-unknown
python3 scripts/preview.py
```

На Windows можно использовать `py -3 scripts/preview.py`. Открой `dist/Hintleaf.html` локально в современном браузере с JavaScript и WebAssembly. Сервер не нужен. Выбери Photoshop, введи «слой» или «Cmd+J», затем переключи ОС. Нажми и удерживай кнопку «Удерживать» 800 мс. Отпусти, чтобы скрыть панель. Для клавиатурной проверки поставь фокус на кнопку и удерживай пробел. Другая клавиша должна отменить показ. Для поиска нажми «Открыть список».

## Документация и разработка

| Материал | Что внутри |
| --- | --- |
| [Исследование](docs/RESEARCH.ru.md) | История, оригинальные экраны, отзывы и пять альтернатив |
| [Продукт и интерфейс](docs/PRODUCT.ru.md) | Жесты, состояния, темы, фокус и разрешения |
| [Архитектура](docs/ARCHITECTURE.ru.md) | Реализованные части, контракты, выбор источника и приватность |
| [macOS](docs/MACOS.ru.md) | AppKit, AX, разрешения, проверка назначений |
| [Windows и Linux](docs/WINDOWS-LINUX.ru.md) | Win32, UI Automation, AT-SPI, порталы, X11 и Wayland |
| [Приёмка 0.1](docs/QA.ru.md) | Матрица приложений, замеры, формула покрытия, отчёт |
| [10 промтов](prompts/README.md) | От первого эксперимента на Mac до проверки готовности выпуска |
| [Правила разработки](AGENTS.md) | Проверки, границы доступа и формат результата |

Первый эксперимент — [задание 01](prompts/README.md). Назначение, добавленное в меню TextEdit через настройки macOS, должно появиться в ответе AX и исчезнуть после удаления. Следующий шаг — сопоставить результаты с меню Photoshop и отдельно проверить инструменты.

## Contributing

Start with a small, reproducible example. Mention the OS, toolkit, app version and keyboard layout. Use synthetic data for tests. Never attach personal documents, unredacted menu trees or real keyboard activity. Run the checks in [AGENTS.md](AGENTS.md). Name the platforms actually tested in the pull request.

## License

[MIT](LICENSE). Hintleaf is an independent project. It includes no code, icons or screenshots from Media Atelier. Third-party names identify the products discussed. External resources retain their own terms.
