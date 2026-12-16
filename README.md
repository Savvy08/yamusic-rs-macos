<div align="center">

<img src="docs/macos/icon.png" width="116" height="116" alt="Яндекс Музыка RS">

# Яндекс Музыка RS (macOS)

Легкий клиент Яндекс Музыки на Rust для Apple Silicon. Форк [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs) (v1.2.1).

[![Релиз](https://img.shields.io/github/v/release/Savvy08/yamusic-rs-macos?label=релиз&color=ffd60a&labelColor=1c1c1f)](https://github.com/Savvy08/yamusic-rs-macos/releases/latest)
![macOS 12+](https://img.shields.io/badge/macOS-Apple%20Silicon-2b2b30?labelColor=1c1c1f)
![Metal](https://img.shields.io/badge/рендер-Metal%20GPU-2b2b30?labelColor=1c1c1f)
![27 МБ](https://img.shields.io/badge/вес-27%20МБ-2b2b30?labelColor=1c1c1f)
![Menu Bar](https://img.shields.io/badge/Menu%20Bar-плеер-2b2b30?labelColor=1c1c1f)

<a href="https://github.com/Savvy08/yamusic-rs-macos/releases/latest"><img height="38" alt="Скачать .dmg" src="https://img.shields.io/badge/macOS-скачать%20.dmg-ffd60a?style=for-the-badge&logo=apple&logoColor=white&labelColor=1c1c1f"></a>

<br><br>

<img src="docs/macos/demo.gif" width="760" alt="Яндекс Музыка RS на macOS">

</div>

## Что сделано под macOS

- Перевел графику на Metal - на Retina-экранах работает плавно, не лагает как софтовый рендер.
- Сделал нормальное маковское окно: скругленные углы, тень, прозрачный верх и родной светофор слева.
- Добавил сворачивание в верхнее меню (Menu Bar): своя монохромная иконка, по клику прямо под ней выпадает карточка-плеер в цвет текущего трека (обложка, лайк, перемотка, громкость, переключение).
- Вынес в настройки отдельный блок **macOS** - можно выбрать, как работает верхний бар: появляется только при сворачивании, висит всегда или полностью выключен.
- Подключил медиа-клавиши на клавиатуре, кнопки наушников и карточку в Пункте управления.
- Токен хранится в Keychain, кэш и настройки лежат в `~/Library`, системная тема, язык и автозапуск работают как положено на маке.
- Сделал маковскую иконку для Dock и аккуратный `.dmg` установщик.

## Скриншоты

<div align="center">

<img src="docs/macos/shot_1_main.png" width="760" alt="Моя волна">

<br>

<img src="docs/macos/shot_3_menubar.png" width="760" alt="Карточка в верхнем меню">

<br>

<img src="docs/macos/shot_2_settings.png" width="760" alt="Настройки macOS">

</div>

## Установка

1. Качаете `.dmg` из [Releases](https://github.com/Savvy08/yamusic-rs-macos/releases/latest).
2. Открываете и перетаскиваете **Яндекс Музыка RS** в **Applications**.
3. Если macOS ругается на неподписанное приложение - в Терминале:

```bash
xattr -cr "/Applications/Яндекс Музыка RS.app"
```

## Сборка самому

Нужен Rust 1.95+ и Xcode Command Line Tools:

```bash
git clone https://github.com/Savvy08/yamusic-rs-macos
cd yamusic-rs-macos
CARGO_BUILD_JOBS=2 cargo build --release --locked
```

Лицензия GPL-3.0, оригинал - [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs).
