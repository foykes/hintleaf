#!/bin/bash
# Works with the system Bash on macOS. No recording, automatic app launches or uploads.
set -eu
cd "$(dirname "$0")/.."
if [ "$#" -gt 1 ]; then
    echo 'Usage: ./scripts/verify-macos.sh [telegram|figma|vscode|codex|--self-test]' >&2
    exit 2
fi
case "${1:-all}" in
    all) set -- telegram figma vscode codex ;;
    telegram|figma|vscode|codex|--self-test) ;;
    *) echo 'Usage: ./scripts/verify-macos.sh [telegram|figma|vscode|codex|--self-test]' >&2; exit 2 ;;
esac
if ! command -v cargo >/dev/null 2>&1; then
    echo 'Нужны Rust 1.85.1+ и Cargo. Инструкция https://rustup.rs/' >&2
    exit 2
fi
if [ "$1" = --self-test ]; then
    exec cargo test --locked -p hintleaf-macos-probe
fi
if [ "$(uname -s)" != Darwin ]; then
    echo 'Для чтения меню запусти скрипт в Терминале на Mac.' >&2
    exit 2
fi
if ! xcode-select -p >/dev/null 2>&1; then
    echo 'Установи инструменты разработчика Apple командой xcode-select --install' >&2
    exit 2
fi
echo 'Сборка диагностики. При первой сборке Cargo скачает зависимости.'
cargo build --quiet --locked --release --target-dir target -p hintleaf-macos-probe
probe=target/release/hintleaf-macos-probe
if ! "$probe" --check; then
    echo 'Нужен «Универсальный доступ» для приложения, из которого ты запустил проверку.'
    echo 'Системные настройки → Конфиденциальность и безопасность → Универсальный доступ.'
    echo 'После выдачи доступа перезапусти Терминал и повтори запуск. Мониторинг ввода не нужен.'
    echo 'Это широкое разрешение. После проверки его можно отозвать.'
    exit 3
fi
echo 'Открой тестовые окна заранее. Скрипт проверит только меню, без ввода или выполнения команд.'
echo 'Для каждой программы нажми Enter в Терминале и за 5 секунд переключись в указанное окно.'
echo 'Оставь окно активным до звукового сигнала (около 7 секунд), затем вернись в Терминал.'
echo 's пропускает программу. q завершает проверку.'
reports=()
result=0
for app in "$@"; do
    case "$app" in
        telegram) title='Telegram (любой из трёх клиентов), без выбранного диалога' ;;
        figma) title='Figma Desktop, пустой файл Design' ;;
        vscode) title='VS Code, пустое окно' ;;
        codex) title='Codex, пустой черновик в режиме Codex' ;;
    esac
    printf '\n%s — Enter / s / q: ' "$title"
    if ! IFS= read -r choice; then result=1; break; fi
    case "$choice" in
        q|Q) result=1; break ;;
        s|S) line="app=$app status=skipped" ;;
        *)
            printf 'Переключись в %s\n' "$title"
            sleep 5
            if ! line=$("$probe" "$app"); then
                result=1
                if [ -z "$line" ]; then line="app=$app status=probe-failed"; fi
            fi
            printf '\a%s\n' "$line"
            ;;
    esac
    reports+=("$line")
done
echo
echo '--- Hintleaf AX ---'
printf 'macOS=%s arch=%s\n' "$(sw_vers -productVersion)" "$(uname -m)"
if [ "${#reports[@]}" -gt 0 ]; then printf '%s\n' "${reports[@]}"; fi
echo '--- end ---'
exit "$result"
