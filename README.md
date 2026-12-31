# ui-scenic · UI-R39

Общий каркас Any Crafts для egui 0.37. Пакет ui-scenic, импорт ui_scenic. Зависимость потребителя в Cargo.toml

```toml
[dependencies]
ui-scenic = { git = "https://github.com/iqch/ui-scenic" }
```

## Подключение

Пример запускается командой `cargo run --example studio`. Animation и Still показывают документы с таймингом и без него. Кнопка + слева перемещает точку по клику. V активирует выделение. Для демонстрации анимации вставьте второй ключ F6, переместите точку, выберите Motion Editor → Span easing → Motion tween. Радиус доступен на вкладке Channels.

1. Создайте Workspace<D> с Mode::Mdi для вкладок или Mode::Sdi для единственного документа. D — данные одного ключа приложения, требуется Clone. Workspace::open возвращает второй документ в Err при занятом SDI. Для замены закройте предыдущий через close_active после подтверждения пользователя.
2. Инициализируйте theme::restyle один раз. Передайте numeric_drag::raw_input из raw_input_hook для непрерывного перетаскивания в Windows. Вызовите Workspace::show из eframe::App::ui. Библиотека не зависит от eframe, он нужен примеру.
3. Реализуйте Extension<D>. new_layer возвращает начальные данные. stage получает преобразования screen/world, painter, response, сцену, изменяемый индекс выбранного слоя, кадр и ID инструмента. Приложение выполняет отрисовку, hit testing и изменение объектов с учётом visible и locked. Нулевой слой рисуется последним. Идентификатор select зарезервирован. Регистрируйте инструменты через add_tool.
4. icons::register принимает SVG из памяти, icons::load читает файл. Общие пиктограммы встроены, кэш текстур принадлежит контексту egui. Повторная регистрация заменяет пиктограмму по имени. Для окрашивания используется альфа-канал.
5. Добавляйте свои строки и секции в Extension::properties через PropertyPane. Меню, открытие файлов, сохранение, undo и проверка несохранённых правок принадлежат приложению. Для отмены закрытия вкладки верните false из Extension::close. По умолчанию закрытие разрешено.

## Модель

Document<D> поддерживает serde при соответствующей поддержке D. Сцены и слои хранятся в порядке отображения. Размеры и FPS общие для документа, длительность задаётся на сцену. Кадры начинаются с 1. Первый ключ слоя нельзя удалить через Timeline. При импорте обеспечьте наличие первого ключа, положительные размеры, FPS и длительность. При fps=None редактор показывает только слои, кадр 1 и сцену. Просмотр сцены масштабируется колесом, средняя кнопка перемещает сцену.

Workspace::motion_editor включает второй режим нижней панели. Layer::held возвращает действующий ключ. Layer::span даёт два значения D и коэффициент интерполяции для приложения. Animation::register регистрирует числовой или логический канал, sample возвращает вычисленное значение. Редактор поддерживает Hold, Linear, Bezier, редактирование касательных, фильтрацию и экстраполяцию. Скаляры и ключи слоя независимы. Применение каналов к объекту реализует приложение.

## Сборка Windows

Из корня checkout iqch/ui-scenic запустите scripts/build/check.cmd для тестов. scripts/build/build.cmd создаёт Cargo.lock при первом запуске, выполняет проверки и release-сборку, затем коммитит файлы ревизии и отправляет текущую ветку в origin. Для локальной сборки без публикации предусмотрен режим validate скрипта cargo-output.ps1.

## Scenic (UI-R4)

`ui_scenic::scenic` — общий формат из GitHub, без pin. `Document<D>` остаётся редактируемой проекцией. `scenic_io::ScenicData` реализуется приложением: read_data/write_data читают и изменяют прикладные свойства и дочерние prim, не уничтожая чужие данные. Первый ключ хранится в Layer, остальные — UiKey. Метаданные, неизвестные prim и свойства сохраняются в scenic_source; идентификаторы существующих сцен и слоёв не зависят от displayName. `parse_scenic` читает текст, `write_scenic` формирует текст, `commit_scenic` обновляет проекцию и закрепляет новые идентификаторы (вызывать перед записью, учитывая возможную ошибку записи). Анимационные настройки редактора временно хранятся в строковых JSON-свойствах uiAnimation/uiMotion/uiMotionChannels.

Ограничения: UI пока использует общие целочисленные FPS/размеры документа и кадры от 1, не вычисляет композицию Scenic. Различающиеся размеры и FPS сцен, дробные FPS отклоняются при импорте. При экспорте размер и FPS распространяются на сцены. Прикладные ссылки при удалении объектов автоматически не исправляются. Формат старой serde-проекции не сохраняет scenic_source; для документов использовать Scenic API.

## Рабочая область UI-R5

Меню и вкладки документов занимают отдельные строки. Слева находятся инструменты и Fit, справа — Properties. Высота нижней панели меняется перетаскиванием разделителя и сохраняется до закрытия рабочего пространства. Stage получает отдельную область с отсечением. Масштаб и панорамирование не меняют границу Timeline.

Под вкладками Timeline и Motion Editor находятся выбор сцены и активный слой. Панель воспроизведения содержит переходы, цикл, номер кадра, FPS, время, ключи и режим интерполяции. Слева от дорожек закреплены имена, видимость и блокировка слоёв. Колесо прокручивает длинный список слоёв. Ползунок справа от Zoom прокручивает кадры, Zoom меняет ширину кадра. Кнопки добавления, удаления и перестановки слоёв находятся внизу.

Интерфейс Extension и схема хранения документов не изменились.

## UI-R6

Для ключей без кривой uiMotion опускается. При чтении допустимо значение null. Workspace::active_index и activate позволяют приложению синхронизировать состояние редактора с вкладками.

UI-R8: scene and transport share one row; SVG keyframe controls (F6 / Shift+F6). Layer header tint follows MotionCraft's 70/30 blend with active/inactive base. Optional `uiLayerColor` int3 persists in Scenic; reset removes the property. Default is neutral, as in MotionCraft. Colour is editable in Properties.

Space — запуск/остановка воспроизведения активного документа (Timeline и Motion Editor), кроме ввода текста и чисел.

Motion Editor: channel-key-on.svg / channel-key-off.svg отображают наличие ключа текущего канала; кнопка переключает ключ на текущем кадре. Иконки доступны для переопределения через icons::load.

Timeline: щелчок по образцу цвета открывает компактный стандартный picker egui; щелчок вне него закрывает picker. Правая кнопка сбрасывает цвет слоя.

UI-R14: drag layer names to reorder; the dock tab strip follows the selected layer header colour. Frame boundaries and key markers are drawn in separate passes.

UI-R16: double-click a layer name to edit it in place; Enter or focus loss commits, Escape cancels.

Names: ASCII identifiers, unique among siblings. Invalid names are rejected. Stable internal prim paths are retained by the editor.

UI-R17: restored layer color and optional motion persistence; requires published SC-R2.

## UI-R18
motion_timeline использует общую сетку Timeline. Хост передаёт видимые строки, глубину и номера кадров изменённых каналов через MotionTracks. События перестановки, раскрытия и сдвига ключей применяет владелец документа. Zoom и прокрутка располагаются в переданной нижней строке.

## UI-R19

`motion_editor::show_channels` открывает стандартный редактор в режиме записи по изменению значения. В этом режиме отключены выбор интервала и ручная вставка пустого ключа. Для перечислений хост передаёт варианты значений. Обычный вызов `show` сохраняет поведение других приложений.

## UI-R21

В Channels выберите видимые каналы. В списке Edit отметьте кривые для правки. Остальные кривые видны тонкими бледными линиями без подсказок и маркеров. Нажмите A для показа отмеченных кривых целиком. Если флажков нет, A показывает все видимые кривые.

Наведите курсор на редактируемую линию, чтобы увидеть цвет, имя, время и значение. X и R красные, Y и G зелёные, B синий, альфа белая. Самостоятельные параметры бирюзовые. Щелчок по образцу меняет цвет в текущем сеансе, правая кнопка восстанавливает стандартный цвет.

Колесо масштабирует относительно курсора. На свободном месте ЛКМ перемещает вид, Ctrl + ЛКМ меняет горизонтальный масштаб, Alt + ЛКМ вертикальный. Для рамки выделения удерживайте Shift.

Перетащите ключ или задайте его время в поле f. Для редактирования касательных выделите ключ сегмента Bezier и потяните жёлтую ручку. Время ключей хранится как float. Курсор воспроизведения остаётся целочисленным. Timeline объединяет события по ближайшему кадру, а Motion Editor позволяет редактировать их раздельно.

Вызов ScalarCurve::sample_at(t) принимает дробное время. KeyMap::times() возвращает точные отметки Time. Метод keys() оставлен для расчёта целочисленной длины документа и округляет вверх. В JSON время записывается десятичной строкой.

## UI-R22

Motion Editor — Ctrl+щелчок по Edit изолирует канал, повторный возвращает прежний набор. Щелчок по имени активирует кривую. Pre и Post задают экстраполяцию активной числовой кривой. Пунктир показывает участки вне ключей. Для выделенного ключа доступны Value и Time с дробным временем. Link handles связывает наклоны касательных Безье.

## Motion Editor и разметка времени

Ctrl при перетаскивании ручки Безье разделяет касательные ключа. Двойной щелчок по ручке подстраивает противоположную и снова связывает наклоны. Ctrl+A выделяет ключи отмеченных каналов, Ctrl+C/X/V копируют, вырезают и вставляют, Delete удаляет. Home и F вписывают кривые.

В MotionCraft откройте Regions в строке воспроизведения. Range создаёт диапазон на текущем кадре. From here и Until here оставляют одну границу открытой. Set переносит границу к указателю времени. Границы включены. Например, Lock на 5–8 защищает ключ 7.75, но допускает правку 8.25. При пересечениях достаточно одного Lock. Pre и Post остаются доступны. Блокировка защищает данные ключа, а изменение интерполяции соседнего участка может изменить вычисленное значение между ключами.

FPS документа хранится как f64. Сцены одного документа используют общую частоту.

## UI-R24

Цветные скобки и названия регионов над шкалой кадров Timeline и Motion Editor. Видимость разметки не меняет защиту ключей.

## UI-R25

Length задаёт длительность воспроизведения и экспорта. Уменьшение длины сохраняет ключи за её пределами. В Motion Editor нажмите Home или F, чтобы увидеть все ключи отмеченных каналов.

## UI-R26

На Timeline колесо прокручивает слои, Ctrl с колесом панорамирует, Alt с колесом масштабирует время у курсора. Home и F вписывают сцену без сброса вертикального положения. На линейке отображаются отрицательные номера, кадры воспроизведения отсчитываются с 1. Разметка регионов находится на самой линейке.

## UI-R28

При переполнении списка слоёв появляется вертикальная полоса прокрутки. Колесо прокручивает слои, Alt+колесо меняет масштаб времени, Ctrl+колесо сдвигает шкалу.

## UI-R29

Кнопки управления слоями находятся слева от линейки кадров. Нижняя строка удалена. Alt+колесо меняет масштаб, Ctrl+колесо сдвигает время, колесо прокручивает список слоёв.

### UI-R31
Motion Editor lists only channels containing keys. Empty curves retain their model state; a new key makes the channel available again.

UI-R31: Убрана суммарная дорожка All над графиком Motion Editor; высота линейки 24 px.

### UI-R32
Workspace: общий transport с именем слоя, замком и Channels; без номера кадра и legacy tween controls.

### UI-R33
Configurable Workspace tween controls: MotionOnly by default; ClassicAndMotion enables frame keys and span tween selection.

Explicit Set Key context menu for supported animated properties.

### UI-R35
Compact Motion Editor channel list, no inline value fields, draggable divider.


### UI-R37
Preserve the final deleted scalar key as a serialized constant without an animation key.

## UI-R37

Channel rows no longer have key buttons; keyed names use heavier text, overflow is ellipsized, and full names appear in tooltips. Interpolation applies only to selected keys; Same for all and Ease presets are removed.

### UI-R38
Shared `motion::PropertyState`, `ScalarCurve::property_state`, and `motion::property_widget`. Applications with independent curve types can use `PropertyState::from_times`. Classic tween key marker in Workspace layer heading. For multi-component controls use the maximum state (key, interpolation, extrapolation, constant).

### UI-R39
Motion Editor key selection and editing preserve the playhead. Ruler scrubbing remains independent.
