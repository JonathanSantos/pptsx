#!/usr/bin/env bash
# Gera em dist/validacao/ os decks da lista do dono (docs/work/VALIDACAO-DONO.md), 16x9 e 4x3, com os PNGs
# de referência ao lado, para abrir no PowerPoint e no Google Slides. Rode da raiz do repositório, depois de
# `cargo build --release`: scripts/validacao-dono.sh
set -euo pipefail
OUT=dist/validacao
PPTSX=target/release/pptsx-rs
[ -x "$PPTSX" ] || { echo "sem $PPTSX: rode cargo build --release" >&2; exit 1; }
rm -rf "$OUT" && mkdir -p "$OUT"
# Um deck com diagnóstico error sai com código 1 e grava o arquivo do mesmo jeito.
build() { "$PPTSX" build "$1" --size 16x9,4x3 --out "$OUT/$2" ${3:-} > /dev/null || true; echo "  $OUT/$2/"; }
echo "Decks para o PowerPoint e o Google Slides:"
build examples/core/calibration.tsx calibracao
build examples/ds-base/examples/demo.tsx demo "--pdf"
build examples/ds-base/examples/charts.tsx charts
build examples/ds-base/examples/showcase.tsx showcase
build examples/core/layout-test.tsx layout-test
build examples/ds-base/examples/dados/graficos.tsx graficos
build examples/ds-base/examples/dados/tabelas.tsx tabelas
build examples/core/diagrams/formas.tsx formas
build examples/core/diagrams/fluxo.tsx fluxo
build examples/core/diagrams/icones.tsx icones
build examples/ds-base/examples/texto/relatorio.tsx relatorio
build examples/ds-base/examples/texto/pesos.tsx pesos "--embed-fonts"
build examples/ds-base/examples/arquivo/arquivo.tsx arquivo
build examples/core/chart-style.tsx estilo-grafico "--pdf"
# Os decks que o próprio binário escreve: o do @pptsx/ds e o catálogo do DS de exemplo.
new="$(mktemp -d)" && trap 'rm -rf "$new"' EXIT
"$PPTSX" init "$new/ds-pptsx" > /dev/null && build "$new/ds-pptsx/deck.tsx" ds-pptsx
"$PPTSX" init "$new/catalogo" --ds examples/ds-base > /dev/null && build "$new/catalogo/deck.tsx" catalogo
