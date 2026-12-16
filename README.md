<div align="center">

<img src="docs/macos/shot_4_icon.png" width="760" alt="Яндекс Музыка RS для macOS">

# Яндекс Музыка RS (macOS)

Нативный клиент Яндекс Музыки на Rust для macOS (Apple Silicon). Форк [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs) на базе v1.2.1.

[![Релиз](https://img.shields.io/github/v/release/Savvy08/yamusic-rs-macos?label=релиз&color=ffd60a&labelColor=1c1c1f)](https://github.com/Savvy08/yamusic-rs-macos/releases/latest)
![macOS 12+](https://img.shields.io/badge/macOS-12%2B%20Apple%20Silicon-2b2b30?labelColor=1c1c1f)
[![GPL-3.0](https://img.shields.io/badge/лицензия-GPL--3.0-2b2b30?labelColor=1c1c1f)](LICENSE)

<a href="https://github.com/Savvy08/yamusic-rs-macos/releases/latest"><img height="38" alt="Скачать .dmg для macOS" src="https://img.shields.io/badge/macOS-скачать%20.dmg-ffd60a?style=for-the-badge&logo=apple&logoColor=white&labelColor=1c1c1f"></a>

<br><br>

<img src="docs/macos/demo.gif" width="760" alt="Демонстрация Яндекс Музыка RS на macOS">

</div>

## Что добавлено и изменено для macOS

- Нативный GPU-рендер Metal (`skia`) вместо программного рендеринга для плавной работы на Retina-экранах.
- Нативное окно macOS (`FullSizeContentView`, прозрачный titlebar, системные скругленные углы, тень и родной светофор слева).
- Верхнее меню macOS (Menu Bar): фирменная монохромная иконка и выпадающая скругленная карточка-плеер в цветах текущего трека (обложка, название, исполнитель, лайк, переключение треков, перемотка, громкость).
- Отдельная секция настроек **macOS**: выбор режима верхнего меню (При сворачивании / Всегда / Выключено).
- Медиа-клавиши клавиатуры, наушников и виджет Now Playing в Пункте управления через `MediaPlayer.framework`.
- Безопасное хранение токена в macOS Keychain (`/usr/bin/security`).
- Системные пути `~/Library/Application Support` и `~/Library/Caches`, нативные диалоги выбора файлов, автозапуск через LaunchAgent, определение светлой/темной темы и языков системы.
- Иконка приложения `AppIcon.icns` по стандарту Apple HIG и оформленный `.dmg` установщик (14 МБ).

## Скриншоты

<div align="center">

<img src="docs/macos/shot_1_main.png" width="760" alt="Главный экран Моя волна">

<br>

<img src="docs/macos/shot_3_menubar.png" width="760" alt="Выпадающая карточка из верхнего меню macOS">

<br>

<img src="docs/macos/shot_2_settings.png" width="760" alt="Секция настроек macOS">

</div>

## Установка

1. Скачайте `yamusic-rs-1.2.1-macos-arm64.dmg` из [Releases](https://github.com/Savvy08/yamusic-rs-macos/releases/latest).
2. Откройте образ и перетащите **Яндекс Музыка RS.app** в **Applications**.
3. Если macOS предупредит о неподписанном разработчике, снимите карантин командой:

```bash
xattr -cr "/Applications/Яндекс Музыка RS.app"
```

## Сборка из исходников

Нужен Rust 1.95+ и Xcode Command Line Tools:

```bash
git clone https://github.com/Savvy08/yamusic-rs-macos
cd yamusic-rs-macos
CARGO_BUILD_JOBS=2 cargo build --release --locked
```

## Лицензия

GPL-3.0, как и оригинальный проект [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs).
