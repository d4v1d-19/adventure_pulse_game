#!/bin/bash
# Recompila el juego para iPhone (y para el simulador) y copia las bibliotecas al proyecto de Xcode.
# Solo hace falta si cambias el código: el proyecto ya trae las bibliotecas compiladas.
# Requiere Rust: https://rustup.rs
set -e
cd "$(dirname "$0")"
# en el repositorio el proyecto de Xcode está en iphone/; en el zip, en la carpeta de al lado
P=iphone/PulsoTravesia-iOS
[ -d "$P" ] || P=../PulsoTravesia-iOS
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
export IPHONEOS_DEPLOYMENT_TARGET=15.0
for t in aarch64-apple-ios aarch64-apple-ios-sim; do
  cargo rustc --release --lib --crate-type staticlib --target "$t"
done
cp target/aarch64-apple-ios/release/libpulso_travesia.a "$P/rust/ios/"
cp target/aarch64-apple-ios-sim/release/libpulso_travesia.a "$P/rust/sim/"
echo "Listo. Abre $P/PulsoTravesia.xcodeproj y presiona ▶ en Xcode."
