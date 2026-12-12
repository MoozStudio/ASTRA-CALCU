# ASTRA Calculator — Rust + Slint

Кроссплатформенный калькулятор ASTRA. Исходный интерфейс Slint и вычислительная логика сохранены. Проект подготовлен для облачной сборки Android APK (ARM64) и Windows EXE через GitHub Actions.

## Что изменено для Android

- Добавлена библиотечная сборка `cdylib`, необходимая Android.
- Добавлена точка входа Android `android_main` и инициализация Slint Android backend.
- Добавлена Android-активность `NativeActivity` и launcher intent.
- Добавлены package id `com.astralab.calculator`, имя ASTRA Calculator и SDK API 26–35.
- Добавлен GitHub Actions workflow для автоматической сборки APK и EXE.
- UI-файл, SVG-иконки и вычислительная логика сохранены.

## Самый простой способ получить APK с телефона

1. Создай репозиторий на https://github.com/new.
2. Загрузи **всё содержимое этой папки** в корень репозитория (не саму внешнюю папку-обёртку).
3. Открой вкладку **Actions** репозитория.
4. Если GitHub попросит разрешить Actions, нажми **I understand my workflows, go ahead and enable them**.
5. Выбери workflow **Build ASTRA Calculator** и нажми **Run workflow**. Он также запускается автоматически при push в `main` или `master`.
6. Дождись зелёного статуса выполнения. Открой завершённый запуск и скачай артефакт **ASTRA-Calculator-Android-APK**.
7. Распакуй ZIP с артефактом и установи APK на телефон. При первом запуске установки из этого источника Android может попросить разрешение.

В том же запуске появится артефакт **ASTRA-Calculator-Windows-EXE**.

## Локальная Android-сборка (если понадобится)

Требуется Rust, Android SDK, Android NDK r30+, Java 17 и target:

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk2 --locked
cargo apk2 build --target aarch64-linux-android --lib --release
```

APK появится в `target/release/apk/`.

## Локальная Windows-сборка

```powershell
cargo build --release --bin wincalc-rust
```

EXE появится в `target/release/wincalc-rust.exe`.

## Проверки

```bash
cargo test --lib
```

> Сборка APK/EXE требует соответствующих SDK/NDK и toolchain. В среде подготовки архива Rust toolchain не установлен, поэтому здесь не удалось выполнить фактическую компиляцию или тесты. Первая сборка в GitHub Actions будет полноценной проверкой конфигурации.
