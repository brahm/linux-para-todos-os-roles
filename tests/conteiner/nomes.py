#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
"""Escreve, para cada distro de um rolê, os nomes de pacote que ele pode
instalar nela, em todos os desktops (D-049), um por linha, em
PASTA/<id>-<versao>.txt (só <id>.txt sem versão, como o Arch).

O tests/conteiner/testar.sh confere dentro do contêiner que cada nome
existe nos repositórios da distro, sem instalar nada: assim o CI pega um
nome errado do Debian, do Fedora ou do Arch antes de uma pessoa (R-001).

    python3 tests/conteiner/nomes.py roles/pronto-para-estudar/role.toml PASTA
"""

import sys
import tomllib
from pathlib import Path

# O campo do passo de pacotes de cada distro, como em src/role.rs.
GERENCIADOR = {"ubuntu": "apt", "debian": "apt", "fedora": "dnf", "arch": "pacman"}


def vale(passo, distro):
    """Se o passo vale na distro, pelo `quando.distros`; o desktop não
    importa aqui, porque todos os desktops são conferidos."""
    distros = passo.get("quando", {}).get("distros")
    if distros is None:
        return True
    return any(
        d["id"] == distro["id"] and d.get("versao") in (None, distro.get("versao"))
        for d in distros
    )


def main():
    manifesto, pasta = Path(sys.argv[1]), Path(sys.argv[2])
    role = tomllib.loads(manifesto.read_text(encoding="utf-8"))
    pasta.mkdir(parents=True, exist_ok=True)
    for distro in role["distros"]:
        campo = GERENCIADOR[distro["id"]]
        nomes = sorted(
            {
                nome
                for passo in role["passos"]
                if passo["tipo"] == "pacotes" and vale(passo, distro)
                for nome in passo.get(campo, [])
            }
        )
        arquivo = distro["id"] + ("-" + distro["versao"] if "versao" in distro else "")
        (pasta / f"{arquivo}.txt").write_text("".join(f"{n}\n" for n in nomes))


if __name__ == "__main__":
    main()
