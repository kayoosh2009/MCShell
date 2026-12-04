#!/usr/bin/env bash
set -e

TARGET="x86_64-pc-windows-gnu"

echo "==> Проверка инструментов кросс-компиляции..."
if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    echo "Установите mingw-w64-gcc: sudo pacman -S mingw-w64-gcc"
    exit 1
fi

if ! rustup target list | grep -q "$TARGET (installed)"; then
    echo "==> Добавляю таргет $TARGET..."
    rustup target add "$TARGET"
fi

echo "==> Подготовка иконки icon.ico..."
if [ -f "icon.png" ]; then
    if command -v magick >/dev/null 2>&1; then
        magick icon.png -define icon:auto-resize=256,128,64,48,32,16 icon.ico
    elif command -v convert >/dev/null 2>&1; then
        convert icon.png -define icon:auto-resize=256,128,64,48,32,16 icon.ico
    else
        echo "Внимание: ImageMagick не найден (sudo pacman -S imagemagick). Пропускаем конвертацию icon.ico."
    fi
fi

echo "==> Сборка MCShell.exe под Windows..."
cargo build --release --target "$TARGET"

cp "target/$TARGET/release/mcshell.exe" "./MCShell.exe"

echo "==> Готово! Создан файл MCShell.exe с иконкой!"