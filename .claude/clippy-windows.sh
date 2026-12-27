#!/bin/sh
# Clippy for the Windows target on Linux, without an SDK: nothing is linked, so C code and resources are not compiled.
# Their build scripts call this file as the archiver, which leaves empty libraries.
case $1 in -out:*) exec touch "${1#-out:}" ;; esac
export CC_x86_64_pc_windows_msvc=true AR_x86_64_pc_windows_msvc="$(realpath "$0")" RC_PATH=true
exec cargo clippy --workspace --all-targets --all-features --target x86_64-pc-windows-msvc "$@"
