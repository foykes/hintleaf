# Hintleaf на Windows и Linux

План реализации и приёмки версии 0.1. Возможности окружения нужно проверять при запуске и после переподключения к системным службам. Сам факт успешной сборки не подтверждает работу панели.

| Среда | Вызов пассивной панели | Как определить цель | Источник команд |
|---|---|---|---|
| Windows | Назначенное сочетание открывает панель, повторное нажатие закрывает | Окно переднего плана и его процесс | UI Automation, для классических меню также Win32 |
| Linux X11 | Удержание сочетания через портал, если доступно | Активное окно EWMH и класс приложения | AT-SPI |
| Linux Wayland | Удержание через портал при наличии поверхности без фокуса | Активное окно AT-SPI или поддерживаемый протокол композитора | AT-SPI |

Во всех средах оставить ручной запуск отдельного окна поиска. Если пассивный показ недоступен, объяснить это в настройках. Обычное окно получает фокус только по явной команде пользователя. В нём доступны навигация с клавиатуры и закрытие через `Esc`. Пассивная панель не должна перехватывать `Esc`, ввод текста или сочетания исходной программы.

## Контекст и данные

1. Перед показом зафиксировать активное окно и приложение. Выдать запросу уникальный номер. Отсеять собственные окна Hintleaf и системный интерфейс запуска. При неизвестной или неоднозначной цели предложить только ручной выбор в окне поиска. Не подставлять последнее активное приложение.
2. Читать только структуру меню и свойства команд в фоновом потоке. Ограничить срок ожидания, глубину обхода и число узлов. Не раскрывать меню программно, не вызывать действия, не читать содержимое документов. Исключить из журналов заголовки окон, названия команд и пути к файлам.
3. До публикации сверить номер запроса и активное окно. При закрытии панели, смене цели или блокировке сеанса отменить запрос и скрыть панель. Поздний результат отбросить, даже если пользователь уже вернулся в прежнее окно. В окне поиска сохранить явно выбранную цель при переходе фокуса в Hintleaf.
4. Пометить происхождение каждой подсказки. Если для выбранной программы ничего нет, показать пустое состояние и предложить выбор профиля. Не считать пустое дерево доказательством отсутствия сочетаний.

| Метка | Что можно утверждать |
|---|---|
| **Меню** | Приложение сообщило сочетание при текущем обходе. Отдельно показывать недоступность команды, если она известна. |
| **Импорт** | Пользователь предоставил снимок своих настроек. Он может устареть после переназначения. |
| **Профиль** | Сочетание указано в справочнике для конкретной программы и платформы. Оно может отличаться от локальной настройки. |

Например, в Photoshop часть инструментов отсутствует в главном меню. [Adobe описывает экспорт текущих сочетаний](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html) через **Edit → Keyboard Shortcuts → Summarize**. При поддержке такого импорта обрабатывать локальный HTML как данные, без выполнения скриптов и загрузки ресурсов. Не выдавать результат за живое меню.

## Windows

Для Win32 и COM использовать [Rust for Windows](https://github.com/microsoft/windows-rs). Отделить поток обработки оконных сообщений от чтения UI Automation.

1. В потоке с очередью сообщений вызвать [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey) с `MOD_NOREPEAT`. Каждое `WM_HOTKEY` нужного идентификатора переключает показ, включая отмену ещё не завершённой загрузки. Отпускание клавиш не закрывает панель. Не регистрировать одиночный модификатор, системные сочетания с Win или зарезервированную F12. При конфликте предложить другую комбинацию и оставить ручной запуск. При замене и выходе освободить регистрацию через [UnregisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-unregisterhotkey).
2. Снять `HWND` через [GetForegroundWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow), затем PID через [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid). Нулевой дескриптор возможен при смене фокуса. PID пригоден для проверки текущего окна, для выбора профиля нужен идентификатор приложения. Во время показа отслеживать `EVENT_SYSTEM_FOREGROUND` через [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) в режиме `WINEVENT_OUTOFCONTEXT`.
3. В [отдельном потоке COM MTA без окон](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading) получить корень через [ElementFromHandle](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomation-elementfromhandle). Для ветвей `MenuBar`, `Menu`, `MenuItem` извлекать имя, доступность и [AcceleratorKey](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids). Пустое значение допустимо. `AccessKey` обозначает мнемонику вроде Alt+F и не заменяет прямое сочетание.
4. Для классического меню проверить [GetMenu](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmenu) и [GetMenuItemInfoW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmenuiteminfow). Из строки `&Close\tAlt+F4` извлечь подпись после табуляции [по соглашению Win32](https://learn.microsoft.com/en-us/windows/win32/menurc/about-menus). Подпись не доказывает, что команда сработает. При закрытом доступе к [приложению с повышенными правами](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview) не запрашивать повышение прав.
5. Показать окно с [WS_EX_NOACTIVATE](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles) и [SWP_NOACTIVATE](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos). Проверить, что исходный `HWND` остался активным.

## Linux

### Сочетание через XDG Desktop Portal

Для X11 и Wayland включить флаг сборки `global_shortcuts` в [ashpd](https://docs.rs/ashpd/latest/ashpd/desktop/global_shortcuts/struct.GlobalShortcuts.html). [GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) сообщает о вызове действия. Идентификатора активного приложения в сигнале нет.

1. Проверить наличие интерфейса, создать сессию через `CreateSession` и подписаться на сигналы. Вызвать `BindShortcuts` один раз за сессию. Значение `preferred_trigger` выражает пожелание. Показывать пользователю фактическое `trigger_description`, если оно возвращено.
2. Проверить, что ответ содержит нужное действие. При отсутствии портала, отказе или пустом списке оставить ручной запуск без повторяющихся запросов разрешения.
3. Фильтровать события по сессии и идентификатору действия. По `Activated` начать показ, по `Deactivated` закрыть его и отменить ожидание данных. Повторный `Activated` при уже открытой панели игнорировать. При `ShortcutsChanged` обновить привязку. При её удалении, [Session.Closed](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Session.html) либо потере D-Bus закрыть панель и сбросить состояние.

### Окно и поверхность

- **X11.** Через [x11rb](https://docs.rs/x11rb/latest/x11rb/) прочитать [EWMH](https://specifications.freedesktop.org/wm/latest-single/) `_NET_ACTIVE_WINDOW` корневого окна. Получить из `WM_CLASS` имя экземпляра и класс. `_NET_WM_PID` может отсутствовать. Для панели применить модель [ICCCM No Input](https://xorg.freedesktop.org/archive/current/doc/xorg-docs/icccm/icccm.html) с `WM_HINTS.input = False` без `WM_TAKE_FOCUS`. Проверить поведение оконного менеджера. Не использовать захват клавиатуры.
- **Wayland.** Сначала проверить активное окно AT-SPI. Если композитор объявляет [wlr-foreign-toplevel-management](https://wayland.app/protocols/wlr-foreign-toplevel-management-unstable-v1), можно сопоставить `app_id` и состояние `activated` после события `done`. Один [ext-foreign-toplevel-list](https://wayland.app/protocols/ext-foreign-toplevel-list-v1) даёт перечень окон без признака активности. Для пассивной панели проверить [wlr-layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1) с `keyboard_interactivity = none`. Эти расширения доступны лишь на части композиторов. Привязки Rust предоставляет [wayland-protocols-wlr](https://docs.rs/wayland-protocols-wlr/latest/wayland_protocols_wlr/). Наличие XWayland не подтверждает видимость всех окон через X11.

### Чтение меню через AT-SPI

Проверять [ACTIVE](https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/enum.StateType.html) на уровне окна. Это состояние бывает и у вложенных элементов. При противоречии с системным источником не смешивать данные разных окон. Если программа однозначно известна, но AT-SPI недоступен, можно показать её импорт или профиль.

Обходить доступные пункты меню через [ActionProxy](https://docs.rs/atspi-proxies/latest/atspi_proxies/action/struct.ActionProxy.html). Для каждого действия разобрать [GetKeyBinding](https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/method.Action.get_key_binding.html) с сохранением пустых полей. Первые два поля описывают работу с меню. Только третье поле содержит прямое сочетание. Например, `;;<Control>o` даёт Ctrl+O. Если третьего поля нет или оно пустое, прямое сочетание неизвестно.

## Приёмочные пробы

Записать версию ОС, окружение и версию целевого приложения. Для Linux отдельно указать X11 или Wayland, композитор и доступные интерфейсы. Использовать тестовые окна с заранее известными командами.

| Проба | Ожидаемый результат |
|---|---|
| Windows, удержать назначенную комбинацию, отпустить и нажать снова | Одно открытие, после отпускания панель остаётся, второе нажатие закрывает |
| Windows, зарегистрировать занятое сочетание, затем выбрать свободное | Видно сообщение о конфликте, новая привязка работает, старая освобождена |
| Windows, сравнить пункт только с `AccessKey` и пункт с `AcceleratorKey` | В списке прямых сочетаний есть только второй пункт |
| Linux, отпустить сочетание до ответа AT-SPI, затем закрыть сессию портала | Запоздавшая панель не появляется, ручной запуск доступен |
| Linux, проверить `;;<Control>o`, `O;<Alt>f:o;` и пустой ответ | Только первая строка даёт прямое сочетание |
| X11 и Wayland, сменить окно A → B → A во время чтения | Старый результат A отброшен. Панель не забирает фокус |
| Wayland без пассивной поверхности, неизвестная цель | Явный запуск поиска открывает выбор приложения без догадок о цели |
| Известное приложение со скрытым меню и локальным профилем | Видна метка «Профиль». При отсутствии данных есть понятное пустое состояние |
