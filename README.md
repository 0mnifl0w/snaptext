# SnapText

**Снимок → аннотации → текст. Всё на вашем устройстве.**

SnapText — десктопное приложение для Windows и Linux: захват экрана,
редактирование снимков и локальное распознавание русского и английского текста.
Интерфейс построен на React, нативная часть — на Rust и Tauri v2.

## Возможности

- Захват выбранного монитора на Windows/X11; системный диалог захвата Wayland.
- Открытие PNG/JPEG, выделение области и обрезка.
- Стрелки, прямоугольники, цветной маркер, скрытие области с размытием.
- Отмена/повтор действий, экспорт обработанного PNG.
- Локальный Tesseract с моделями `rus+eng`, редактирование и копирование текста.
- SQLite-история с FTS5-поиском по русскому и английскому тексту.
- Системный трей и глобальные сочетания там, где окружение их поддерживает.

Облачные API, телеметрия и отправка снимков отсутствуют. Во время сборки
нужна сеть для зависимостей и OCR-моделей; распознавание работает офлайн.

## Использование

1. Нажмите **Новый снимок** и выделите область мышью на полноэкранном снимке.
   Отпустите кнопку для открытия области в редакторе; Escape отменяет захват.
   Также можно открыть готовое изображение.
2. Выберите инструмент и перетащите мышь по изображению.
3. Нажмите **Распознать текст**, проверьте результат и скопируйте его.
4. Сохраните PNG или снимок с текстом в историю.

OCR и история получают изображение с применёнными аннотациями. Изменение
снимка очищает старый OCR-текст. После скрытия конфиденциальной области
распознайте изображение заново. Размытие не гарантирует необратимого удаления
секрета: для особо чувствительных данных удалите всю область обрезкой.

## Горячие клавиши

| Сочетание | Действие |
| --- | --- |
| Ctrl+Shift+S | Новый снимок (глобальное) |
| Ctrl+Shift+T | Захват с распознаванием (глобальное) |
| 1 / 2 / 3 / 4 / 5 | Обрезка / стрелка / прямоугольник / маркер / блюр |
| Ctrl+Z | Отмена |
| Ctrl+Shift+Z | Повтор |
| Ctrl+S | Экспорт PNG |
| Escape | Закрыть настройки |

Конфликт глобального сочетания показывается в настройках. На Wayland приложение
запрашивает регистрацию через GlobalShortcuts portal. При отсутствии поддержки назначьте средствами
GNOME/KDE команды `snaptext --capture` и `snaptext --ocr`. Для захвата нужен
работающий `xdg-desktop-portal` и backend вашего окружения, например
`xdg-desktop-portal-gnome`, `xdg-desktop-portal-kde` или `xdg-desktop-portal-wlr`.
Подтверждение доступа и доступные режимы зависят от portal. Трей также зависит
от рабочего окружения; на GNOME может понадобиться расширение AppIndicator.

## Установка

После публикации релиза установщики находятся в разделе **Releases**:

- Windows x64: `.msi` или NSIS `.exe`; требуется WebView2 Runtime.
- Debian/Ubuntu x64: `sudo apt install ./SnapText_*.deb`.
- Linux x64: `chmod +x SnapText_*.AppImage`, затем запустите файл.

Установщики не подписаны сертификатом издателя. Сборки Linux создаются на
Ubuntu 24.04; совместимость с более старыми glibc не предполагается.
DEB объявляет зависимости Tesseract и portal. AppImage содержит OCR-движок,
модели и вспомогательные библиотеки; системные WebKit/graphics/portal и
совместимая glibc всё равно необходимы.

## Сборка Windows

Нужны Node.js **22.12+**, Rust stable, Visual Studio Build Tools с workload
Desktop development with C++, Windows SDK, WebView2 и Tesseract 5.

```powershell
winget install OpenJS.NodeJS.LTS
winget install Rustlang.Rustup
winget install UB-Mannheim.TesseractOCR
npm ci
./scripts/prepare-ocr.ps1
npm run tauri -- dev
```

Если Tesseract установлен в другом каталоге:

```powershell
./scripts/prepare-ocr.ps1 -TesseractDirectory 'D:\Tools\Tesseract-OCR'
```

Создание установщиков:

```powershell
npm run tauri -- build --bundles msi,nsis
```

## Сборка Linux

Пример для Ubuntu 24.04:

```bash
sudo apt-get update
sudo apt-get install -y build-essential curl pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf \
  libxdo-dev libxcb-randr0-dev libxcb-shm0-dev libgbm-dev libclang-dev \
  libpipewire-0.3-dev libspa-0.2-dev \
  tesseract-ocr tesseract-ocr-rus tesseract-ocr-eng xdg-desktop-portal
# Установите Rust stable и Node.js 22.12+ подходящим для вашей системы способом.
npm ci
bash scripts/prepare-ocr.sh
npm run tauri -- dev
npm run tauri -- build --bundles deb,appimage
```

Результат: `src-tauri/target/release/bundle/`.
Для разработки можно использовать системный Tesseract. Переменные
`SNAPTEXT_TESSERACT` и `SNAPTEXT_TESSDATA` задают путь к движку и каталогу
моделей. В пользовательском интерфейсе произвольный запуск команд недоступен.

## Архитектура

```mermaid
flowchart LR
    UI[React + Canvas] -->|IPC| Native[Tauri / Rust]
    Native --> Capture[xcap / Wayland portal]
    Native --> Core[snaptext-core]
    Core --> Images[Пиксельная обработка]
    Core --> OCR[Tesseract rus + eng]
    Core --> History[SQLite FTS5 + PNG]
```

| Каталог | Ответственность |
| --- | --- |
| `crates/snaptext-core/src/image_ops.rs` | Проверка границ, обрезка, блюр, подготовка OCR |
| `crates/snaptext-core/src/ocr.rs` | Локальный процесс OCR, тайм-аут, очистка временных данных |
| `crates/snaptext-core/src/history.rs` | SQLite, FTS5 и файлы истории |
| `src-tauri/src/` | Команды, окна, захват, трей и сочетания |
| `src/editor.ts`, `src/ScreenshotEditor.tsx` | Геометрия и Canvas с undo/redo |
| `src/App.tsx` | История, распознавание и пользовательский сценарий |
| `scripts/` | Подготовка OCR-ресурсов и fixtures |

Тяжёлые операции выполняются вне UI-потока. Изображения ограничены 60 Мп,
запросы истории параметризованы, идентификаторы файлов — UUID. OCR имеет
тайм-аут 45 секунд. Качество зависит от масштаба, контраста и шрифта;
рукописный текст и произвольная вёрстка не гарантируются.

## Данные

База `history.db` и каталог `images/` находятся в системном каталоге данных
`io.snaptext.desktop`. Точный путь показан в настройках. База и PNG не
зашифрованы. Удаление элемента убирает запись и связанный файл, но не является
криптографическим стиранием. Несохранённый оригинал хранится в памяти редактора
до открытия другого изображения или закрытия приложения.

## Проверки

```bash
cargo test --workspace
cargo test -p snaptext-core --test ocr_real -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
npm test
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```

Второй тест требует настоящий Tesseract с обеими моделями и запускается
обязательно в CI. Он проверяет чтение русских/английских слов и цифр из
фиксированного PNG. Остальные тесты используют настоящие изображения и
временную SQLite-базу. Тесты редактора проверяют HiDPI-координаты и undo/redo.

Ручная матрица перед релизом: Windows с разным DPI и несколькими мониторами;
Linux X11; GNOME Wayland; KDE Wayland; системное разрешение захвата;
конфликт хоткеев; отсутствие трея; распознавание без сети. Автоматическая
сборка сама по себе не подтверждает эти сценарии.

## GitHub Actions

`ci.yml` проверяет ядро, реальный OCR, тесты UI, frontend build и компиляцию
десктопной части на Windows/Linux.
`release.yml` по тегу `v*` собирает MSI/EXE и DEB/AppImage, создаёт черновик
релиза и прикладывает артефакты. Ручной запуск собирает артефакты без релиза.
Перед публикацией черновика проверьте установщики на обеих ОС.

## Лицензия

Код SnapText: [MIT](LICENSE). Tesseract и модели: Apache-2.0.
Уведомления сторонних компонентов находятся в `resources/notices/` и
подготовленном каталоге OCR. Они включаются в установщики отдельно от MIT.
