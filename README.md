# PHP Semantic Highlighting

Плагин для OpenIDEA 0.1.57 со схемой `PhpStorm PHP Dark`. Палитра сверена с активной `Islands Dark` в PhpStorm. Провайдер разбирает текущий буфер PHP, включая несохранённые правки.

## Установка

1. В OpenIDEA для Windows откройте **Settings → Plugins**, затем через шестерёнку выберите **Install Plugin from Package File…** и установите `dist/php.semantic-highlighting-0.1.3.zip`.
2. В **Settings → Appearance & Behavior → Appearance → Theme** выберите **PhpStorm PHP Dark**.
3. В **Settings → Editor → Color Scheme** выберите **Theme default**. Встроенная тема задаёт палитру. Явно выбранная схема, например `Dark PHP` от версии 0.1.1, перекрывает её цвета.
4. Переоткройте PHP-файл. В окне WSL-проекта код плагина загружается на стороне WSL автоматически.

## Палитра

| Элемент PHP | Цвет |
| --- | --- |
| Фон редактора | `#191A1C` |
| Имена и скобки атрибутов | `#B3AE60` |
| Метки именованных аргументов с двоеточием | `#467CDA` |
| Локальные переменные, `$this`, обычные параметры и объявления продвигаемых свойств | `#9876AA` |
| Обращения к полям объекта | `#C77DBB` |
| Константы классов и варианты enum | `#9876AA`, курсив |
| Встроенные типы, приведения, `readonly`, `isset` и `instanceof` | `#CF8E6D` |
| Вызовы и импорты функций | `#57AAF7` |

OpenIDEA 0.1.57 не предоставляет токен для именованного аргумента, поэтому провайдер использует слот `Macro`, а тема окрашивает его независимо от `Parameter`. Выбор темы действует на весь редактор. Общие атрибуты темы, включая цвет макросов и параметров, используются и другими языками. В OpenIDEA типы внутри PHPDoc сохраняют цвет комментария. Подсказки, диагностику и оформление интерфейса контролирует IDE.

## Сборка

Для нативных тестов нужен C-компилятор для установленного Rust toolchain. Для WASM нужен Clang с поддержкой `wasm32-wasip2` и [sysroot WASI SDK](https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-30). Пример для PowerShell при наличии `clang` в `PATH`.

```powershell
$env:CC_wasm32_wasip2 = 'clang'
$env:WASI_SYSROOT = 'C:\path\to\wasi-sysroot-30.0'
rustup target add wasm32-wasip2
cargo test --locked
openidea-plugin build
openidea-plugin check
openidea-plugin pack --out dist/php.semantic-highlighting-0.1.3.zip
openidea-plugin check dist/php.semantic-highlighting-0.1.3.zip
```

Для ручной проверки подходит `examples/OpenIdeaPhpHighlightingProbe.php`.
