# ui-scenic · UI-R14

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
