#!/bin/bash

# Build Rust release version
cargo build --release

# Run benchmarks
hyperfine --warmup 20 --runs 100 \
    './target/release/Day1' \
    'python3 old.py' \
    'python3 boti.py' \
    'python3 main.py' 