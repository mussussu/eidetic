#!/bin/bash
# Wrapper script to run Eidetic in development mode
# Fixes snap library conflicts

cd "$(dirname "$0")"
LD_PRELOAD=/lib/x86_64-linux-gnu/libpthread.so.0 ./src-tauri/target/debug/eidetic "$@"
