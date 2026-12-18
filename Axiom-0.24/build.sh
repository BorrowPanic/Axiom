#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH=/ucrt64/bin:/usr/bin:$PATH
pacman -S --needed --noconfirm make mingw-w64-ucrt-x86_64-gcc curl
cd core/src
make -j4 build ARCH=x86-64-avx2 COMP=mingw COMPCXX=g++ EXE=axiom.exe
cp axiom.exe ../../axiom.exe
cd ../..
{ printf 'uci\nisready\nposition startpos\ngo depth 5\n'; sleep 3; printf 'quit\n'; } | ./axiom.exe | tee build-check.log
grep -q '^uciok' build-check.log
grep -q '^readyok' build-check.log
grep -q '^bestmove ' build-check.log
