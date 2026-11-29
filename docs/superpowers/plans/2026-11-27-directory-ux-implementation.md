# Vetka Directory UX Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development. Complete the two foundation stages in order, then execute the feature lanes in parallel. Steps use checkbox syntax.

**Цель.** Перевести консоль Vetka на типизированные сценарии, обновить рабочие экраны и сохранить маршрут ПКМ → «Свойства» → отдельное окно.

**Архитектура.** Модульный монолит с одним владельцем сеанса, исходящими портами и проекциями для Slint. Переходный мост обслуживает существующие точки входа и предоставляет обеим сторонам один экземпляр демопровайдера на сеанс.

**Стек.** Rust 1.100, Edition 2024, Slint и slint-build 1.19.0, Winit, software renderer, accessibility.

**Спецификация.** [2026-11-27-directory-ux-design.md](../specs/2026-11-27-directory-ux-design.md)

## Общие ограничения

- Сохранить публичные callbacks Slint, публичные Rust-экспорты и семантику существующих операций, кроме утверждённых изменений интерфейса и обязательного подтверждения массового удаления.
- Слои и направление импортов определены в спецификации. Подключение сети, фонового production-I/O, постоянного хранилища, исправление массового переноса и идентификации массовых окон свойств не входят в этот план.
- Этапы 1 и 2 не меняют файлы экранов. Первым переносом, затрагивающим экран, будет задача этапа 3 после прохождения обоих гейтов.
- В обновляемых UI-файлах цвет, отступы, типографика и размеры берутся из фундамента. Текстовые пары ≥ 4,5:1, значимые границы и индикаторы фокуса ≥ 3:1, шаг отступов 4 px. Метрики, значения палитры и тексты по утверждённой спецификации.
- Основное окно проверяется на 1240×780, 900×600 и 700×490, диалоги на их минимумах. Проверка 125% и 150% выполняется на доступных платформах с поддержкой масштабирования. Проверка визуальной иерархии выполняется разработчиком по макетам.
- Для атомарного коммита брать только файлы задачи. При отсутствии git-метаданных сохранить изменения в рабочей папке и явно указать, что фиксация коммитом недоступна.
- Фильтры команд Cargo ниже относятся к именам новых тестов. Красная проверка — регрессия или отсутствующий контракт, зелёная — ожидаемые тесты найдены и прошли. Ошибка получения зависимости или запуск с нулём тестов не считается результатом.

## Приоритеты ревью

| Риск | Проверка |
| --- | --- |
| Фоновый ответ предыдущего сеанса или запроса перезаписывает список | 1.3 — `session_completion_rejects_stale` |
| Старая форма пишет в отдельный демокаталог или обновляет только старое представление | 1.5 — `bridge_refreshes_both_paths_once` |
| После изменения выделения подтверждение удаляет другие объекты, повторно запускается или удаляет поддерево | 3.O1 — `bulk_delete_uses_pinned_ids_once`, `bulk_delete_preserves_guards`; 3.I — реальные входы |
| После сужения окна активный фильтр скрыт и выдача выглядит пустым контейнером | 3.C2 — `catalog_filter_visible_at_min_size` |
| Окно свойств закрывается при отказе записи или теряет черновик при обновлении каталога | 3.P1 — `properties_failed_save_preserves_draft` |

## Владение файлами

| Владелец | Файлы и ответственность |
| --- | --- |
| Интегратор | `src/lib.rs`, `src/bootstrap.rs`, `src/domain/**`, `src/directory/mod.rs`, `src/infra/**`, `src/app/{mod,contracts,ports,session,routing}.rs`, `src/ui/mod.rs`, `src/ui/directory.rs`, `src/ui/window_manager.rs`, общий `src/ui/bindings/mod.rs` и `tests/full_ui_e2e_test.rs`. Один владелец переносит или удаляет legacy-привязки после подключения фич |
| UI-фундамент | `ui/components/{design,primitives,window_frame,content_state}.slint`, `tests/ui_foundation_test.rs`, `tests/fixtures/ui_foundation.slint` |
| C — оболочка и каталог | `src/app/catalog/**`, `src/ui/bindings/catalog.rs`, `ui/main_window.slint`, `ui/views/**`, `ui/components/{directory_sidebar,menu_bar,toolbar,context_menu,workspace_controls,workspace_table,shell_action,session_map}.slint`. При необходимости новые компоненты каталога в `ui/components/catalog/**` |
| P — свойства | `src/app/properties/**`, `src/ui/bindings/properties.rs`, `src/ui/properties/**`, `ui/properties/**` |
| S — поиск и выбор | `src/app/search/**`, `src/ui/bindings/search.rs`, `src/ui/dialogs/find.rs`, `ui/dialogs/{find_window,object_picker_dialog}.slint` |
| O — операции | `src/app/operations/**`, `src/ui/bindings/operations.rs`, `src/ui/dialogs/{actions,wizards}.rs`, остальные `ui/dialogs/*.slint`, включая новый `bulk_delete_dialog.slint` |

Интегратор владеет общим экспортом `src/ui/dialogs/mod.rs`, регистрацией адаптеров и изменениями межфичевых контрактов. Адаптеры используют зарегистрированные команды и цели, без прямого создания окон соседней фичи. На этапе 3 параллельны дорожки C/P/S/O; внутри дорожки задачи выполняются в указанном порядке. Дорожки используют согласованные сигнатуры и независимые фикстуры. Интеграция следует после локального ревью каждой дорожки.

## Этап 1 — архитектурный каркас

### 1.1. Отделить домен и демопровайдера от публичного фасада

**Файлы.** Создать `src/domain/{mod,attributes,security,query}.rs`, `src/infra/{mod,demo/mod}.rs`. Изменить `src/{lib.rs,directory/mod.rs}`. Перенести содержимое соответствующих файлов из `src/directory/`.

**Контракт.** `domain::{ObjectId, ObjectKind, Entry, AdAttributes, DomainInfo}` — единые типы. `vetka::directory::{DirectoryReader, DirectoryEditor, DemoDirectory, Entry, ObjectId, ObjectKind}` сохраняет прежние сигнатуры и идентичность типов.

- [ ] Проверка `domain_legacy_facade_round_trip` в `tests/directory_engine_test.rs`: присвоение доменного типа в совместимый тип через доступный тестовый вход и существующее создание/поиск демообъекта возвращают тот же ID. Если доменный модуль закрыт для интеграционных тестов, проверку идентичности поместить в unit-тест `src/domain/mod.rs`, а сценарии оставить в существующем тесте.
- [ ] `cargo test --locked -p vetka domain_legacy_facade_round_trip` до правки фиксирует отсутствие нового маршрута.
- [ ] Перенести типы, LDAP-вычисление и чистые правила; оставить данные и мутации демо в инфраструктуре. Публичные методы локализации в фасаде сохранить для старых вызывающих, новый UI локализует типы сам.
- [ ] `cargo test --locked -p vetka domain_legacy_facade_round_trip` и `cargo test --locked --test directory_engine_test` проходят.
- [ ] Коммит `refactor: separate directory domain and demo adapter`.

### 1.2. Типизировать исходящие порты и состояния

**Файлы.** Создать `src/app/{mod,contracts,ports}.rs`; изменить `src/lib.rs`, `src/infra/demo/mod.rs`.

**Контракт.** `DirectoryReadPort::{children(&self, ContainerId) -> Result<Vec<Entry>, DirectoryError>, lookup(&self, ObjectId) -> Result<Option<Entry>, DirectoryError>, find(&self, SearchSpec) -> Result<Vec<Entry>, DirectoryError>}`; `DirectoryWritePort::{update(&mut self, ObjectId, EntryPatch) -> Result<(), DirectoryError>, delete(&mut self, ObjectId, DeleteMode) -> Result<(), DirectoryError>}`. Доменные идентификаторы и перечисления доступны через прикладной контракт. Остальные используемые чтения и записи добавлять типизированными методами в том же порте, сверяя сигнатуры с публичными `DirectoryReader` и `DirectoryEditor` и сохраняя их фасад. `DeleteMode::{ObjectOnly, ExplicitSubtree}`. В `EntryPatch` отсутствие значения означает «без изменения», явное пустое значение очищает поле. `LoadState<T>`, `EmptyReason`, `SubmitState`, `DirectoryError`, `AppError`, `Recovery`, `SessionId` и `RequestId` по спецификации.

- [ ] Тесты `ports_outcomes_`: `Ok(vec![])` для пустого контейнера, `Ok(None)` для отсутствующего объекта, `Err(ProtectedObject)` для защищённого удаления. Явно пустое описание очищается; отсутствующий patch оставляет прежнее. Совместимый API сохраняет старое сообщение об ошибке защиты.
- [ ] `cargo test --locked -p vetka --lib ports_outcomes_` фиксирует отсутствующие типы или несоответствие.
- [ ] Реализовать порты через общие демооперации. Ошибки классифицировать в месте возникновения. Сохранить алгоритм поиска, правила защиты и поведение публичного фасада.
- [ ] `cargo test --locked -p vetka --lib ports_outcomes_` и `cargo test --locked --test directory_engine_test` проходят.
- [ ] Коммит `feat: define typed directory ports and results`.

### 1.3. Ввести владельца сеанса и тестовый сквозной маршрут

**Файлы.** Создать `src/app/session.rs`, `src/infra/execution.rs`; изменить `src/app/{mod,contracts}.rs`, `src/infra/mod.rs`.

**Контракт.** `SessionState` единолично меняет прикладное состояние. `Session::dispatch(&mut self, command: AppCommand) -> AppUpdate`, `Session::complete(&mut self, completion: Completion) -> AppUpdate`. `AppUpdate` содержит только изменившиеся проекции и разовые эффекты. `AppCommand` маршрутизирует команды фич. `Completion` несёт идентификаторы сеанса и запроса и типизированный результат. Быстрое демо выполняет запрос синхронно через порт. Для тестового маршрута начать с `CatalogCommand::Refresh` и `PropertiesCommand::Apply { window, changes }`.

- [ ] Тесты `session_`: `session_completion_rejects_stale` подаёт результаты старого запроса в том же сеансе и старого сеанса и проверяет, что новый снимок не изменился. `session_applies_description_through_demo_port` читает объект, сохраняет описание и проверяет новую проекцию без потери фильтра. Добавить отказ записи через подставной порт.
- [ ] `cargo test --locked -p vetka --lib session_` фиксирует отсутствие рабочего маршрута.
- [ ] Реализовать переходы, диспетчеризацию, фильтрацию устаревших результатов и публикацию изменений. Вызов редактора выполняется один раз на принятую команду. Фонового клиента в рабочее приложение не подключать.
- [ ] `cargo test --locked -p vetka --lib session_` проходит.
- [ ] Коммит `feat: coordinate directory state and updates in one session`.

### 1.4. Зафиксировать контракт окна и возврата результата

**Файлы.** Создать `src/app/routing.rs`; изменить `src/app/{mod,contracts,session}.rs`.

**Контракт.** `WindowRequest { origin: WindowId, target: WindowTarget }`, `WindowResult::{ObjectsSelected { origin: WindowId, ids: Vec<ObjectId> }, Cancelled { origin: WindowId }}`. Сеанс сопоставляет запрос и результат с `SessionId` и `RequestId`. `WindowTarget` различает одиночные/массовые свойства, операции по объекту, окно поиска и выбор объектов. Для подтверждений операций цель позволяет передать идентификатор запроса; набор объектов принадлежит `app/operations`.

- [ ] Тесты `window_route_`: открыть свойства из поиска с ID выбранной записи; вернуть выбор объектов именно инициатору; отмена не меняет поля; повторы, закрытый инициатор и другой сеанс игнорируются.
- [ ] `cargo test --locked -p vetka --lib window_route_` показывает отсутствие маршрута.
- [ ] Реализовать маршрутизацию в сеансе. Разовые эффекты открытия/закрытия возвращаются через `AppUpdate`. Цели не содержат дескрипторы Slint.
- [ ] `cargo test --locked -p vetka --lib window_route_` проходит.
- [ ] Коммит `feat: route window requests and results by session`.

### 1.5. Собрать переходный мост и закрыть гейт 1

**Файлы.** Создать `src/bootstrap.rs`, `src/infra/demo/compat.rs`, `tests/architecture_boundaries_test.rs`; изменить `src/{lib,main}.rs`, `src/ui/{mod,directory}.rs`, `src/app/{mod,contracts,session,routing}.rs`. Экраны Slint остаются прежними.

**Контракт.** Точка сборки владеет созданием одного демопровайдера на сеанс. Compat-адаптер сохраняет старые вызовы и делит экземпляр с портами. После успешной записи одна инвалидация после освобождения заимствования обновляет обе стороны. `vetka::ui::run()` остаётся совместимой точкой входа.

- [ ] Добавить `bridge_refreshes_both_paths_once`: проверить старую запись → новый снимок и новую запись → старое обновление, один вызов провайдера и одно уведомление на изменение. После смены сеанса убедиться, что прежний адаптер не обновляет новый каталог. В `architecture_boundaries_test` проверить запреты импортов из спеки, с явным перечнем временных legacy-вызовов.
- [ ] Запустить `cargo test --locked -p vetka bridge_` и `cargo test --locked --test architecture_boundaries_test`. До подключения моста тесты фиксируют отсутствие пути.
- [ ] Связать фасад, порты и сеанс. Доставлять уведомления после записи и после освобождения заимствования. До этапа 3 зафиксировать формы `CatalogCommand`, `PropertiesCommand`, `SearchCommand`, `OperationsCommand` и снимков, перечисленные в задачах дорожек, а также регистрацию их обработчиков в диспетчере. На первом этапе покрыть исполняемым тестом только сквозной маршрут 1.3 и протокол окон 1.4. Остальные точки входа работают через текущий мост, пока их не подключит дорожка. Изменения общих типов после гейта согласует интегратор.
- [ ] Повторить обе проверки, затем выполнить процедуру гейта 1 ниже.
- [ ] Коммит `refactor: wire one directory provider per session` и зафиксировать результаты гейта 1 для той же ревизии.

## Этап 2 — токены и базовые UI-примитивы

### 2.1. Свести тему в один источник

**Файлы.** Изменить `ui/components/design.slint`; создать `tests/ui_foundation_test.rs`, `tests/fixtures/ui_foundation.slint`.

**Контракт.** Сохранить `Theme`, `Glyph`, `StatusBadge` для старых вызовов. Экспортировать семантические цвета, четыре типографических роли и метрики `space-1`…`space-6`, `space-8`, `space-10` для 4/8/12/16/20/24/32/40 px. Темой определяются роли всех компонентов и брейкпоинты 880/1080 px и 560 px доступной ширины списка.

- [ ] Тесты `theme_`: сверить шкалы из спецификации, вычислить контраст фактических экспортируемых пар через фикстуру. Проверить text ≥ 4,5 для всех назначенных фонов, границы/фокус ≥ 3,0. Зафиксировать состояния selected, disabled и pressed.
- [ ] `cargo test --locked --test ui_foundation_test theme_` до правки фиксирует недостающие токены.
- [ ] Добавить токены рубрик «Дизайн-токены и базовые компоненты» и «Компоновка и ресайз». Подвязать старые имена темы к значениям, сохранив действующие экспортируемые свойства и внешний вид текущих экранов до переезда.
- [ ] `cargo test --locked --test ui_foundation_test theme_` проходит.
- [ ] Коммит `feat: define semantic Slint theme tokens`.

### 2.2. Реализовать примитивы ввода и действий

**Файлы.** Создать `ui/components/primitives.slint`; дополнить обе фикстуры этапа 2.

**Контракт.** `UiButton { label, variant, enabled, activated() }`, `UiField { label, value, error-text, edited(string), accepted() }`, `UiFilter { current, options, changed(int) }`. `UiButton` поддерживает основные, вторичные, опасные и иконные действия. Пользовательская активация для мыши, клавиатуры и accessibility выдаёт один callback; обновление проекции поля его не вызывает.

- [ ] Тесты `controls_`: disabled блокирует активацию, каждая поддерживаемая активация вызывает команду один раз; запись в `value` адаптером не имитирует пользовательский ввод. Фикстура компилирует все варианты.
- [ ] `cargo test --locked --test ui_foundation_test controls_` показывает отсутствие примитивов.
- [ ] Реализовать примитивы Slint с видимым фокусом, доступными именами и состояниями из темы. Стандартные виджеты применять там, где они позволяют соблюсти роли и метрики.
- [ ] `cargo test --locked --test ui_foundation_test controls_` проходит; визуально проверить hover/pressed/focus/disabled, когда доступен запуск фикстуры.
- [ ] Коммит `feat: add accessible tokenized Slint controls`.

### 2.3. Реализовать композицию окна, списка и состояний

**Файлы.** Создать `ui/components/{window_frame,content_state}.slint`; дополнить `ui/components/primitives.slint` и фикстуры этапа 2.

**Контракт.** `WindowFrame` принимает заголовок и слоты тела и действий; `ContentState { state, title, detail, action-label, action() }`. `UiRow`, `UiColumnHeader` и `UiMenuItem` получают текст, выбранность/направление, enabled и callback активации. Адаптер кодирует прикладное состояние в Slint-перечисление. Idle, Loading, Empty, Error и Ready различаются; готовые данные принадлежат экрану.

- [ ] Тесты `composition_`: с минимальными размерами тело прокручивается, кнопки доступны; Empty и Error выводят заданный текст и действие; Loading не вызывает повторную отправку; выбранность строки и сортировка получают доступные метки.
- [ ] `cargo test --locked --test ui_foundation_test composition_` фиксирует отсутствие композиционных элементов.
- [ ] Реализовать компоненты через лейауты, `ScrollView`, доступные действия и токены. Экраны не импортируют их до гейта 2.
- [ ] Повторить `cargo test --locked --test ui_foundation_test`, затем выполнить процедуру гейта 2.
- [ ] Коммит `feat: add reusable Slint window and content states` и зафиксировать результаты гейта 2 для той же ревизии.

## Этап 3 — параллельный перенос фич

### 3.C1. Перенести контекст каталога, выделение и команды

**Файлы.** Создать `src/app/catalog/{mod,state}.rs`, `src/ui/bindings/catalog.rs`; координатор подключает их в экспортах.

**Контракт.** `CatalogCommand` включает `Browse(ObjectId)`, `Select { id, mode: SelectionMode }`, `ClearSelection`, `Search(String)`, `Filter(KindFilter)`, `Sort(SortKey)`, `Refresh` и `RequestDeleteSelection`. `CatalogSnapshot` предоставляет контейнер, путь, дерево, строки, выбранные ID, запрос, фильтр, сортировку и `LoadState`. Удаление запрашивается у прикладной маршрутизации. Фича C не реализует подтверждение или провайдерскую запись.

- [ ] Тесты `catalog_state_`: Ctrl/Shift сохраняют действующую семантику; переход контейнера и очистка запроса работают как раньше; ноль строк различает контейнер, запрос и активный фильтр; выбор не публикует команду открытия свойств.
- [ ] `cargo test --locked -p vetka --lib catalog_state_` фиксирует отсутствие новой проекции.
- [ ] Перенести дерево, сортировку, настройки вида, выбор, поиск и счётчики из `Browser` в состояние каталога. Сохранить тот же scope поиска и сортировочные ключи. Адаптер публикует готовые строки в `ListView`.
- [ ] Повторить `cargo test --locked -p vetka --lib catalog_state_`.
- [ ] Коммит `refactor: move catalog state behind typed commands`.

### 3.C2. Обновить старт, рабочую область, меню и дерево

**Файлы.** `ui/main_window.slint`, `ui/views/{auth_view,home_view,directory_workspace}.slint`, компоненты дорожки C, `src/ui/bindings/catalog.rs`.

**Контракт.** Команды 3.C1 и маршрутизация 1.4. Существующие `open-properties(key)` и `delete-selected()` — входы адаптера. Фильтр, поиск и контекстная команда доступны при любом `toolbar-visible`.

- [ ] Тесты `catalog_filter_visible_at_min_size` и `catalog_view_`: фильтр виден и сбрасывается при 700×490, высота списка одинакова при смене выделения, ПКМ использует ID строки, Alt+Enter вызывает то же действие, сортировка по описанию доступна при скрытой колонке. Фикстура отображает длинный DN и 10 000 строк.
- [ ] `cargo test --locked -p vetka --lib catalog_` фиксирует расхождения. Runtime-проверка раскладки и клавиатуры проводится на собранном приложении в 3.I.
- [ ] Собрать широкую и узкую раскладки по спецификации. Удалить нижние карточки и дубли. Перенести счётчики в «Вид», команды в меню. Реализовать доступное контекстное меню у указателя, компактное дерево, один статус, явные Empty/Loading/Error. F2, F5, Ctrl+F, Escape и обычная навигация остаются.
- [ ] Повторить `cargo test --locked -p vetka --lib catalog_`, проверить 1240×780, 900×600, 700×490.
- [ ] Коммит `feat: redesign the directory workspace around the list`.

### 3.P1. Перевести свойства и черновики на прикладное состояние

**Файлы.** Создать `src/app/properties/{mod,draft}.rs`, `src/ui/bindings/properties.rs`; изменить `src/ui/properties/**`.

**Контракт.** `PropertiesCommand::{Edit { window, changes }, Apply { window, changes }, Accept { window, changes }, Cancel { window }}`, `PropertiesSnapshot` содержит цель, поля, dirty и `SubmitState`. Успешный `Accept` закрывает окно. `Apply` обновляет проекцию и оставляет окно. Ошибка сохраняет черновик. Массовые флаги остаются совместимыми.

- [ ] Тесты `properties_`: `properties_failed_save_preserves_draft` подаёт отказ записи после изменения описания, затем обновление каталога. Сравнить черновик, dirty и открытое окно. Проверить Apply, OK, Cancel, очистку описания и обновление видимой строки.
- [ ] `cargo test --locked -p vetka --lib properties_` фиксирует прежнюю потерю ошибки или отсутствие команды.
- [ ] Перенести черновики и записи в `app/properties`, включая встроенные изменения членства, разрешений и атрибутов. Сохранить совместимые функции окон. Разрешение выбора объекта идёт через результат маршрута 1.4.
- [ ] Повторить `cargo test --locked -p vetka --lib properties_`; каждый из тестов отказа и успешного сохранения должен быть найден.
- [ ] Коммит `refactor: own property drafts and saves in the application layer`.

### 3.P2. Обновить отдельные окна и вкладки свойств

**Файлы.** `ui/properties/**`, `src/ui/bindings/properties.rs`.

**Контракт.** Команды и снимки 3.P1, `WindowFrame`, примитивы из задач 2.2–2.3. Существующие `ok_clicked`, `cancel_clicked`, `apply_clicked` остаются входами адаптера.

- [ ] Тесты `properties_layout_`: при минимальной ширине доступны все 10 вкладок для пользователя и компьютера, «Описание» есть на «Общие» для каждого одиночного окна; «Применить» соответствует dirty и состоянию записи. Фикстуры строят длинные значения, пустой список участников, ошибку и Loading.
- [ ] `cargo test --locked -p vetka --lib properties_layout_` фиксирует расхождения.
- [ ] Мигрировать окна пользователя, компьютера, группы, OU, ресурса и массовых свойств. Обновить общие вкладки «Объект», «Безопасность», редактор атрибутов. Закрепить кнопки, отключить повтор записи во время реальной операции, сохранить доступ к секциям и полным значениям.
- [ ] Повторить `cargo test --locked -p vetka --lib properties_` и выполнить smoke на минимумах окон.
- [ ] Коммит `feat: redesign standalone object property windows`.

### 3.S1. Перенести поиск и разрешение объектов за порт

**Файлы.** Создать `src/app/search/{mod,resolve}.rs`, `src/ui/bindings/search.rs`; изменить `src/ui/dialogs/find.rs`.

**Контракт.** `SearchCommand::{Run(SearchSpec), Clear, ResolveNames { origin: WindowId, input: String }, AcceptResolved { origin: WindowId }}`. `FindSnapshot` включает критерии, результаты и состояние; разрешение имени возвращает статус на строку. Команды из выдачи используют маршрут 1.4.

- [ ] Тесты `search_scenario_`: до первого поиска Idle, пустая успешная выдача Empty, отказ Failed; обычный и LDAP-поиск дают прежние ответы на одном наборе; частичный выбор возвращает элементы по текущим правилам и только инициатору.
- [ ] `cargo test --locked -p vetka --lib search_scenario_` фиксирует отсутствие новой схемы.
- [ ] Перенести чтение каталога, выбор scope, проверку имён и проекции в `app/search`. Обратные вызовы совместимой точки входа оставлять как оболочку.
- [ ] Повторить `cargo test --locked -p vetka --lib search_scenario_`.
- [ ] Коммит `refactor: route search and object selection through typed ports`.

### 3.S2. Обновить окна поиска и выбора

**Файлы.** `ui/dialogs/{find_window,object_picker_dialog}.slint`, `src/ui/bindings/search.rs`.

**Контракт.** Снимки 3.S1 и UI-фундамент. Сохраняются обычный и LDAP-режимы и прежние входные callbacks.

- [ ] Тесты `search_layout_`: на минимальной ширине доступны «Найти», «Проверить имена» и отмена; ошибка сохраняет LDAP-ввод; частично разрешённые имена имеют разные статусы, доступные без цвета.
- [ ] `cargo test --locked -p vetka --lib search_layout_` фиксирует расхождения.
- [ ] Вписать формы и выдачу в `WindowFrame` и `ContentState`. Длинный ввод доступен полностью, большие результаты проверяются с `ListView`, окно различает Idle и выполненный поиск без совпадений.
- [ ] Повторить `cargo test --locked -p vetka --lib search_`.
- [ ] Коммит `feat: redesign criteria search and the object picker`.

### 3.O1. Добавить защищённый сценарий подтверждения массового удаления

**Файлы.** Создать `src/app/operations/{mod,bulk_delete}.rs`, `src/ui/bindings/operations.rs`, `ui/dialogs/bulk_delete_dialog.slint`; интегратор экспортирует окно в `src/ui/dialogs/mod.rs` и связывает callback в задаче 3.I.

**Контракт.** `OperationsCommand::{RequestBulkDelete { origin: WindowId, ids: Vec<ObjectId> }, ConfirmBulkDelete { request: RequestId }, CancelBulkDelete { request: RequestId }}`. Сеанс хранит `PendingBulkDelete { request, session, ids }`. Диалог получает снимок количества и целей. Подтверждение потребляет запрос один раз и вызывает порт `delete(id, DeleteMode::ObjectOnly)` для каждого ID по существующей семантике. Сохраняется сводный результат массовой операции.

- [ ] Тесты `bulk_delete_` на подставном порте: запрос и отмена — 0 вызовов; `bulk_delete_uses_pinned_ids_once` меняет выделение после запроса и дважды посылает подтверждение, проверяя только исходные ID по одному разу; `bulk_delete_preserves_guards` проверяет отказ защищённому объекту, отсутствие рекурсии, пустой набор и старый сеанс. Несколько одинаковых ID дают одну цель. Диалог проверяется на начальный фокус отмены.
- [ ] `cargo test --locked -p vetka --lib bulk_delete_` фиксирует отсутствие безопасного маршрута.
- [ ] Реализовать single-use подтверждение в `app/operations`, адаптер отдельного окна и закрытие как отмену. Глобальный Delete, меню и контекстные действия проходят через этот сценарий после интеграции. Строка с одиночной целью по-прежнему использует одиночное подтверждение. Прежний прямой массовый вызов удаляется из маршрута при интеграции.
- [ ] Повторить `cargo test --locked -p vetka --lib bulk_delete_`; сверить сигналы диалога с UI-фундаментом.
- [ ] Коммит `feat: require explicit confirmation for bulk deletion`.

### 3.O2. Перенести создание объектов и мастер пользователя

**Файлы.** `src/app/operations/{mod,wizards}.rs`, `src/ui/bindings/operations.rs`, `src/ui/dialogs/wizards.rs`, `ui/dialogs/{new_user_wizard,new_group_dialog,new_computer_dialog,new_ou_dialog}.slint`.

**Контракт.** `OperationsCommand::{OpenCreate { parent: ObjectId, kind: ObjectKind }, NextCreate { window: WindowId }, SubmitCreate { window: WindowId }}`. Черновик формы и переход назад привязаны к окну. Проекция содержит контейнер и шаг. Команда передаёт пароль только при сохранении.

- [ ] Тесты `operations_create_`: три шага пользователя с паролем и итогом, создание группы/компьютера/OU, ошибка последнего шага сохраняет открытое окно и введённые несекретные поля.
- [ ] `cargo test --locked -p vetka --lib operations_create_` фиксирует отсутствие прикладного маршрута.
- [ ] Перенести сценарии создания, сохранив проверки и правила провайдера. Подключить общий каркас к мастеру и коротким формам, включая Empty/Loading/Error.
- [ ] Повторить `cargo test --locked -p vetka --lib operations_create_` и существующие E2E создания.
- [ ] Коммит `feat: migrate object creation workflows`.

### 3.O3. Перенести операции над объектом

**Файлы.** `src/app/operations/{mod,objects}.rs`, `src/ui/bindings/operations.rs`, `src/ui/dialogs/actions.rs`, `ui/dialogs/{rename,move,reset_password,delete_confirm}_dialog.slint`.

**Контракт.** `OperationsCommand::{OpenObjectAction { id: ObjectId, action: ObjectAction }, SubmitObjectAction { window: WindowId }}`. `ObjectAction` различает переименование, перенос, сброс пароля и удаление; команды буфера и включения/отключения передают типизированные цели через маршрутизацию. Одиночное удаление передаёт рекурсию из существующего явного подтверждения.

- [ ] Тесты `operations_object_`: переименование, перенос, сброс пароля, защищённое удаление, удаление пустого контейнера и явное удаление поддерева. Проверить ошибки назначения и существующую семантику включения/отключения и буфера объектов.
- [ ] `cargo test --locked -p vetka --lib operations_object_` фиксирует отсутствие прикладного маршрута.
- [ ] Вынести сценарии в `app/operations/objects.rs` и применить общий каркас к четырём формам. Сохранить публичные обёртки контроллеров. Массовый перенос работает по ранее согласованным ограничениям.
- [ ] Повторить `cargo test --locked -p vetka --lib operations_object_` и существующие тесты одиночного удаления и сброса пароля.
- [ ] Коммит `feat: migrate typed object action workflows`.

### 3.O4. Перенести администрирование домена

**Файлы.** `src/app/operations/{mod,domain}.rs`, `src/ui/bindings/operations.rs`, оставшиеся доменные секции `src/ui/dialogs/{actions,wizards}.rs`, `ui/dialogs/{fsmo_dialog,raise_dfl_dialog,delegation_wizard}.slint`.

**Контракт.** `OperationsCommand::{OpenDomainAction { container: ObjectId, action: DomainAction }, SubmitDomainAction { window: WindowId }}`. `DomainAction` различает FSMO, уровень домена и делегирование. Выбор делегатов использует маршрут 1.4. Снимок содержит текущий шаг, настройку и статус операции.

- [ ] Тесты `operations_domain_`: успешный перенос роли, ошибочный контроллер домена, повышение уровня и выбор нескольких делегатов с возвратом в исходный мастер. Проверить пустую цель и ошибку сохранения.
- [ ] `cargo test --locked -p vetka --lib operations_domain_` фиксирует отсутствие прикладного маршрута.
- [ ] Перенести три сценария и применить общий каркас. Сохранить существующие проверки и правила провайдера. Заглушки подключения сохраняют прежнее поведение.
- [ ] Повторить `cargo test --locked -p vetka --lib operations_domain_` и `cargo test --locked --test full_ui_e2e_test`.
- [ ] Коммит `feat: migrate domain administration workflows`.

### 3.I. Подключить дорожки, убрать обходы и закрыть гейт 3

**Файлы.** `src/bootstrap.rs`, `src/ui/{mod,directory,window_manager}.rs`, `src/ui/bindings/mod.rs`, `src/ui/dialogs/mod.rs`, `tests/{full_ui_e2e_test,architecture_boundaries_test}.rs`. Исправления в файлах фич вносит владелец соответствующей дорожки.

**Контракт.** Точка сборки регистрирует адаптеры, сеанс публикует снимки, `WindowManager` управляет видимым окном. Старые публичные маршруты снаружи ведут через те же прикладные команды. На новый UI исключения legacy-пути больше не распространяются.

- [ ] Добавить `test_e2e_catalog_properties_window_routes` и `test_e2e_bulk_delete_routes_require_confirmation`. Пройти ПКМ/Alt+Enter и поиск → свойства для поддерживаемых типов, повторный вызов окна, редактирование/отмену, выбор с возвратом. Для меню, контекстных действий, верхней панели если она вызывает удаление и клавиши Delete проверить 0 записей до подтверждения, отмену, затем удаление только снимка целей.
- [ ] Запустить `cargo test --locked --test full_ui_e2e_test` и проверку границ. Старый маршрут с прямым вызовом удаления должен провалить новую сквозную проверку.
- [ ] Подключить дорожки. Удалить или изолировать дубли из `Browser` и старых контроллеров. Проверить поиском `delete-selected`, `delete_selected` и `open-delete` все активные маршруты, включая `workspace_table.slint`, где обработчик строки может перехватывать Delete раньше `home_view.slint`. При множественном выделении клавиша ведёт к массовому подтверждению из обоих обработчиков. Убрать из обновлённых Slint-файлов локальные литералы оформления и прямые импорты провайдера из UI.
- [ ] Повторить сквозные и архитектурные тесты. В живом приложении пройти матрицу размеров и состояний, фокус, клавиатурные маршруты, обновление после сохранения, ПКМ и поднятие существующего окна. Проверить подтверждение защищённого объекта и отсутствие записи при закрытии окна. Выполнить процедуру гейта 3.
- [ ] Коммит `feat: integrate and verify the directory UX migration` и зафиксировать результаты гейта 3 для той же ревизии.

## Процедура гейтов после этапов 1, 2 и 3

Выполнять обе команды из корня проекта на одной проверяемой ревизии:

```sh
cargo build --locked
cargo test --locked --workspace
```

| Гейт | Что подтверждается дополнительно |
| --- | --- |
| 1 | Архитектурные ограничения, мост, маршрутизация, чтение/запись от команды до снимка. Файлы экранов без изменений |
| 2 | Компиляция Slint-фикстуры, контраст, состояния и доступность базовых примитивов. Файлы экранов без изменений |
| 3 | Сквозные маршруты и отсутствие прямых вызовов каталога из нового UI. Матрица состояний, размеров и управления окнами, включая подтверждение массового удаления |

Если зависимости доступны в песочнице, исполнитель запускает команды сам. Если Slint 1.19.0 отсутствует в кэше и доступ к реестру заблокирован, исполнитель сообщает номер гейта, точную ревизию или соответствующий набор правок и ошибку получения зависимости. Пользователь запускает обе команды локально и сообщает результаты. До получения двух успешных результатов статус гейта — «ожидает локальной проверки». При падении исправить причину на том же этапе и повторить обе команды для исправленной ревизии. На третьем гейте визуальные проверки проводятся там, где доступно запущенное приложение.

## Соответствие спецификации задачам

| Пункт спецификации | Задачи |
| --- | --- |
| Слои, состояние, контракты, ошибки, совместимость | 1.1–1.5, 3.I |
| Токены, контраст, общие состояния и набор контролов | 2.1–2.3, 3.I |
| Старт, каталог, пресеты размера, дерево, фильтр, меню | 3.C1, 3.C2, 3.I |
| ПКМ → свойства, отдельное окно, описание, вкладки | 1.4, 3.C2, 3.P1, 3.P2, 3.I |
| Поиск, результат в инициировавшее окно | 1.4, 3.S1, 3.S2, 3.I |
| Создание, операции с объектами и доменом | 3.O2–3.O4, 3.I |
| Подтверждение массового удаления | 3.O1, 3.I |
| Матрица Empty/Loading/Error, читаемость и масштаб | 2.3, все визуальные задачи этапа 3, 3.I |
