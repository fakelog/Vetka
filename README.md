# Vetka

Vetka — настольное приложение на Rust и Slint, которое разрабатывается как замена оснастке «Пользователи и компьютеры Active Directory» (ADUC).

## Сборка и запуск

Установите Rust 1.100 или новее с Cargo. Vetka использует Rust Edition 2024 и Slint 1.19.0 с бэкендом Winit и программным рендерингом.

Если в `Cargo.lock` ещё указана версия Slint 1.14.1, обновите файл из корня проекта в среде с доступом к crates.io.

```sh
cargo update -p slint -p slint-build
```

Для сборки и запуска выполните следующие команды из корня проекта.

```sh
cargo build --locked
cargo run --locked
cargo test --locked --workspace
```

Имя пакета и исполняемого файла — `vetka`.

## Документация

- [Техническое задание](docs/Vetka-ADUC-Spec.md)
- [Дорожная карта](docs/Vetka-ADUC-Roadmap.md)
