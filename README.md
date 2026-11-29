# Auto-Fish для Horizon

Авторыбалка для [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3, переписанный на Rust).

Присяд с удочкой в руке включает режим, ещё один присяд — выключает. Пока режим включён,
мод сам забрасывает удочку, ждёт поклёвку и подсекает, потом забрасывает снова.

## Установка

Мод собран в WebAssembly: **ничего компилировать не нужно**, игра грузит его в песочнице
со своими лимитами времени и памяти. Ставится штатно, как любой мод Horizon.

**Из лаунчера:** Mods → **Add from GitHub** → `https://github.com/Matvel007/horizon-auto-fish`
(лаунчер берёт `.hmod` из последнего релиза).

**Из терминала:**

```sh
horizon-launcher mods add-github https://github.com/Matvel007/horizon-auto-fish
```

**Вручную:** положите `auto_fish.hmod` из [релиза](https://github.com/Matvel007/horizon-auto-fish/releases/latest)
в папку `horizon-mods/` рядом с `options.txt` и добавьте строку в `horizon-mods.txt`:

```text
mod.auto_fish:true
```

**Выключить или удалить:**

```sh
horizon-launcher mods disable auto_fish   # выключить
horizon-launcher mods remove auto_fish    # удалить
```

## Как пользоваться

1. Возьмите удочку в основную руку.
2. Присядьте — короткий звук подтвердит включение (высокий — вкл, низкий — выкл).
3. Смотрите на воду: мод забросит, дождётся поклёвки и подсечёт.
4. Присяд с удочкой ещё раз — выключить.

Если убрать удочку из руки, мод замирает и ждёт её возвращения: режим при этом не сбрасывается.

## Как это работает

Всё на стороне клиента, сервер видит обычную игру:

- поклёвку мод слышит по звуку `minecraft:entity.fishing_bobber.splash`, который ванильный
  боббер играет ровно в момент поклёвки;
- заброс и подсечку он делает обычной клавишей `key.use`, то есть теми же пакетами, что и
  рука игрока;
- чужие поклёвки отсеиваются по расстоянию: свой боббер всегда рядом с игроком.

Мод не трогает файлы игры, не патчит её код и ничего не отправляет в сеть.

## Сборка из исходников

Нужен Rust 1.99.1 (тот же, что у лаунчера) и `cargo horizon-mod`:

```sh
rustup toolchain install 1.99.1 --component rust-src --target wasm32-unknown-unknown
cargo install --locked --git https://github.com/rdbtCVS/horizon --rev f1bb66f353cf67f2aa4665293fc75c8d91186fc7 cargo-horizon-mod
cargo horizon-mod update        # подтянуть SDK в .horizon/sdk/
cargo horizon-mod build --wasm  # получить target/horizon-mod/auto_fish.hmod
```

Проверка пакета без запуска кода:

```sh
cargo horizon-mod check target/horizon-mod/auto_fish.hmod
```

`cargo horizon-mod update` берёт SDK из подписанных релизов Horizon. Если для вашей сборки
SDK ещё не опубликован, соберите его из исходников игры (`tools/prebuilt_game.py build`) —
либо собирайте мод прямо внутри чекаута игры, тогда тул использует её дерево.

## Совместимость

| | |
| --- | --- |
| Minecraft | 26.3 |
| Horizon | Nightly 2026-11-22 (`f1bb66f`); мод собран под её API 0.2 |
| Сторона | клиент |
| Права | `registries` (объявлено манифестом, мод не регистрирует контент) |
| Песочница | да, WebAssembly |

## Лицензия

MIT, см. [LICENSE](LICENSE).
