#!/bin/bash

set -xe

TS="python3 test/test.py"
CR="cargo run --"

RUSTFLAGS=-Awarnings cargo test

$CR examples/hello.dry
$TS test/hello.txt

#$CR examples/fizzbuzz.dry
#$TS test/fizzbuzz.txt
