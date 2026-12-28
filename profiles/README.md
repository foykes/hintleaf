# Примеры сочетаний

[demo.tsv](demo.tsv) содержит небольшую ручную выборку для проверки интерфейса. Названия даны по-русски и могут отличаться от переводов в программах. Стандартное назначение зависит от версии, раскладки, режима и настроек пользователя.

| Ключ | Выборка | Где сверять |
| --- | --- | --- |
| photoshop | 24 действия на macOS и Windows | [Adobe](https://helpx.adobe.com/photoshop/using/default-keyboard-shortcuts.html) |
| finder | 12 действий на macOS | [Apple](https://support.apple.com/en-us/102650) |
| firefox | 12 действий на трёх ОС | [Mozilla](https://support.mozilla.org/en-US/kb/keyboard-shortcuts-perform-firefox-tasks-quickly) |
| vscode | 12 действий на трёх ОС | [Visual Studio Code](https://code.visualstudio.com/docs/reference/default-keybindings) |
| telegram | 12 действий в Telegram for macOS | [Таблица сочетаний в исходниках Telegram](https://github.com/TelegramMessenger/telegram-macos/blob/46a3378ec05122a2adddd6ba32e0419f6c770a26/packages/SettingsUI/Sources/SettingsUI/Loom/settings.shortcuts.loom) |
| figma | 12 действий в Figma Design на macOS | [Фигуры](https://help.figma.com/hc/en-us/articles/360040450133-Shape-tools), [фреймы](https://help.figma.com/hc/en-us/articles/360041539473-Frames-in-Figma-Design), [масштаб и вид](https://help.figma.com/hc/en-us/articles/360041065034-Adjust-your-zoom-and-view-options) |
| codex | 12 действий в настольном OpenAI Codex на macOS | [Команды настольного приложения OpenAI](https://developers.openai.com/codex/app/commands/) |

## Справочные ориентиры на Mac

Здесь перечислены примеры для сравнения со справкой. Во время [замера меню](../docs/MACOS.ru.md) не нажимай эти сочетания.

Справочные примеры сверены с опубликованными источниками 28 декабря 2026 года. Они не подтверждают, что конкретная версия приложения показывает команду в системном меню. Для проверки запиши версию клиента и раскладку, затем сравни подсказку со встроенной справкой и личными назначениями. Например, в Telegram ⌘B меняет начертание текста, а в VS Code и Codex переключает боковую панель.

- **Telegram.** Профиль предназначен для [нативного клиента](https://github.com/TelegramMessenger/telegram-macos/blob/46a3378ec05122a2adddd6ba32e0419f6c770a26/INSTALL.md) с идентификатором `ru.keepcoder.Telegram`. Ориентиры — ⌘K в списке чатов и ⌘U при выделении текста в черновике. Для смены аккаунта нужно несколько аккаунтов. [Telegram Desktop и веб-клиенты](https://telegram.org/apps) могут использовать [другие назначения](https://github.com/telegramdesktop/tdesktop/wiki/Keyboard-Shortcuts).
- **Figma.** Открой редактируемый файл Design в [Figma Desktop](https://help.figma.com/hc/en-us/articles/17719332934167-Configure-desktop-app-settings-via-a-property-list-on-macOS). Выйди из режима ввода текста. Сравни ⇧1 и ⇧2 при выделенном фрейме. Буква R на холсте выбирает прямоугольник. Раскладку можно проверить в [панели Keyboard shortcuts](https://help.figma.com/hc/en-us/articles/360040328653-Use-Figma-products-with-a-keyboard). В FigJam, Dev Mode и браузере набор доступных действий может отличаться.
- **VS Code.** В [редакторе сочетаний](https://code.visualstudio.com/docs/configure/keybindings) проверь оба шага стандартного назначения Zen Mode — ⌘K, затем Z. Учитывай расширения и пользовательские настройки.
- **Codex.** Выборка относится к приложению Codex для macOS. У Codex CLI и расширения редактора свои команды. В [общем справочнике OpenAI](https://learn.chatgpt.com/docs/reference/commands) выбери macOS. Пометка `Codex only` есть, например, у нижней панели ⌘J и бокового чата ⌥⌘S. Сочетание для справки — ⌘/. Доступность зависит от режима и фокуса. Для терминала после `Ctrl+` в таблице стоит обратная кавычка.

## Формат данных

UTF-8, табуляция между шестью полями. В первой строке указаны ключ программы, группа, подпись, macOS, Windows и Linux. В значении клавиши знак `+` соединяет модификаторы с клавишей, пробел отделяет следующий шаг. Дефис означает отсутствие строки для данной ОС. Этот упрощённый формат не описывает клавиши «плюс», «минус», точную версию, локальную привязку или доступность команды.

Чтобы дополнить демонстрацию, добавь строки и ссылку на справочник, проверь уникальность пути и клавиши на целевой платформе. Для новой программы добавь её в список `apps` в макете и справку CLI. Запусти `cargo test --locked --workspace` и пересобери макет. Не копируй целые чужие базы, иллюстрации и текст справки. Не публикуй персональные экспорты.
