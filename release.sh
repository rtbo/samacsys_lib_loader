#!/bin/sh

set -e

cargo build --release
install -D target/release/samacsys_lib_loader -t ~/.local/bin
echo "samacsys_lib_loader has been installed to ~/.local/bin"
