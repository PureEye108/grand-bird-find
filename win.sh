#!/bin/bash
# builds the Windows program with its icon
cd "$(dirname "$0")"; mkdir -p target
echo '1 ICON "assets/icon.ico"' > target/icon.rc
x86_64-w64-mingw32-windres target/icon.rc -O coff -o target/icon.o
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-arg=$PWD/target/icon.o -C target-feature=+crt-static"
cargo build --release --target x86_64-pc-windows-gnu 2>&1 | grep -E "^error" -A12
cp target/x86_64-pc-windows-gnu/release/grand_bird_learning.exe "target/Grand Bird Learning.exe" && x86_64-w64-mingw32-strip "target/Grand Bird Learning.exe"; ls -la "target/Grand Bird Learning.exe"
x86_64-w64-mingw32-objdump -p "target/Grand Bird Learning.exe" | grep -E "DLL Name|NvOpt|AmdPower"
