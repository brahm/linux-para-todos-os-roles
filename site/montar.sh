#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

# Monta o site em _site/, a pasta que o GitHub Pages publica (D-007, D-022):
#
#   1. copia as páginas (o início, o manual e a de erro) e o estilo de site/;
#   2. copia de marca/ as imagens que as páginas usam (D-009);
#   3. gera o painel do projeto em _site/painel/ (S-002);
#   4. confere que todo link e toda imagem das páginas apontam para algo
#      que existe.
#
# Uso: site/montar.sh
# Quem chama: o CI (checks.yml), a publicação (site.yml) e o
# scripts/check-all.sh. Para ver o resultado: abra _site/index.html.

set -euo pipefail
cd "$(dirname "$0")/.."

# A pasta é sempre esta, sem opção de trocar: o script a apaga antes de
# montar, e um caminho vindo de fora poderia apagar o que não devia.
destino=_site

rm -rf "$destino"
mkdir -p "$destino/marca" "$destino/painel"

cp site/index.html site/manual.html site/roles.html site/pronto-para-estudar.html site/404.html site/estilo.css "$destino/"

# Só as imagens que as páginas usam. O ícone ganha um nome curto porque o
# nome original é o identificador do aplicativo, que só importa no pacote.
cp marca/logotipo/logotipo-horizontal.svg \
   marca/logotipo/logotipo-horizontal-escuro.svg \
   marca/logotipo/bora-horizontal.svg \
   marca/logotipo/bora-horizontal-escuro.svg \
   marca/png/imagem-social.png \
   "$destino/marca/"
cp marca/icones/hicolor/scalable/apps/br.com.brahm.Bora.svg "$destino/marca/icone.svg"

python3 scripts/dashboard.py --out "$destino/painel/index.html"

python3 scripts/conferir-site.py "$destino"
