# miau

Picks a random cat image and prints it to your terminal using [chafa](https://github.com/hpjansson/chafa).

## Install

You need `chafa` installed first, then:

```bash
bash install.sh
```

Or build it yourself:

```bash
cargo build --release
cp target/release/miau ~/.local/bin/
cp -r assets/* ~/.local/share/miau/
```

## Usage

```bash
miau
```

It grabs a random image from `~/.local/share/miau/` and pipes it through `chafa`.

## Assets

Includes a small gallery of cat photos:

- smirk.png
- chill.png
- tounge.png
- wtf.png
- catfish.png
- vacuum.png
- shocked.png

Drop more images in `~/.local/share/miau/` if you want. It supports png, jpeg, jpg, and webp.
