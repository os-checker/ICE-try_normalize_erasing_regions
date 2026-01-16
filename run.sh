#!/bin/bash
# export LD_LIBRARY_PATH=$(rustc --print sysroot)/lib
cargo r -- examples/repro.rs
