#!/bin/bash

set -e 
cargo build --release

mkdir -p ~/.local/bin
mkdir -p ~/.local/share/miau

cp target/release/miau ~/.local/bin/
cp -r assets/* ~/.local/share/miau/

echo "miau installed"
