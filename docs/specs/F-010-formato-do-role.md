# F-010, F-011 e F-018: o formato do rolê, a leitura e o esquema

## Objetivo

Um rolê é um roteiro reversível que deixa a máquina pronta para um uso
(D-002). Esta página define o arquivo que descreve um rolê, como o `bora`
o lê e recusa o que foge do formato, e o esquema que o próprio `bora` usa
para validar e, a partir da P5, para criar e adaptar rolês (D-031, D-037).

## O arquivo

Cada rolê é uma pasta com um `role.toml`, o manifesto, em TOML (D-039).
O manifesto traz tudo: o texto, as distros validadas, os requisitos da
máquina e os passos. O conteúdo dos arquivos que o rolê escreve vem
dentro dele, para um rolê ser um arquivo só, com uma soma de verificação
só, quando o catálogo chegar (P2).

```toml
formato = 1
id = "pronto-para-estudar"
nome = "Pronto para estudar"
resumo = "Navegador, editor de texto, leitor de PDF e o básico para estudar"
descricao = """
O que o rolê faz, como faz e por quê, em quantas linhas precisar.
"""
distros = [{ id = "ubuntu", versao = "24.04" }, { id = "arch" }]
requisitos = { arquiteturas = ["x86_64"], memoria_mib = 2048, disco_mib = 4096 }

[[passos]]
tipo = "pacotes"
descricao = "Instala o leitor de PDF"
apt = ["evince"]
dnf = ["evince"]
pacman = ["evince"]

[[passos]]
tipo = "arquivo"
descricao = "Abre o PDF no leitor por padrão"
caminho = "~/.config/mimeapps.list"
conteudo = "[Default Applications]\napplication/pdf=org.gnome.Evince.desktop\n"
modo = 0o644

[[passos]]
tipo = "comando"
descricao = "Liga a sincronização do relógio"
aplicar = ["timedatectl", "set-ntp", "true"]
conferir = ["sh", "-c", "timedatectl show -p NTP --value | grep -qx yes"]
desfazer = ["timedatectl", "set-ntp", "false"]
```

### Os passos

Cada passo tem um `tipo`, e cada tipo sabe aplicar, conferir e desfazer
(D-040). Assim as três operações de D-002 ficam no próprio passo, e o
desfazer não depende de alguém ter escrito um roteiro de volta certo.

| Tipo | Aplicar | Conferir | Desfazer |
| --- | --- | --- | --- |
| `pacotes` | Instala, com o gerenciador da máquina, os pacotes que ainda não estão instalados | Todos os pacotes da lista estão instalados | Remove só os que este passo instalou |
| `arquivo` | Guarda o arquivo que existia e escreve o novo, inteiro | O arquivo existe, com o conteúdo e as permissões do rolê | Devolve o arquivo que existia, ou apaga o que o passo criou |
| `comando` | Roda `aplicar` | `conferir` sai com 0 | Roda `desfazer` |

Um passo pode ter `quando`, que diz em que desktop e em que distro ele
vale (D-049). O `bora` descobre o desktop pelas sessões instaladas e
pergunta se a pessoa prefere os aplicativos feitos para ele; quem não
prefere, ou não usa GNOME nem Plasma, fica com `outro`. Antes da revisão,
o rolê perde os passos que não valem, e a numeração e o registro são os
do rolê que sobra.

```toml
[[passos]]
tipo = "pacotes"
descricao = "Instala o leitor de PDF do GNOME"
apt = ["papers"]
quando = { desktop = ["gnome"], distros = [{ id = "ubuntu", versao = "26.04" }] }
```

Os pacotes têm o nome em cada gerenciador, `apt`, `dnf` e `pacman`,
porque o mesmo programa muda de nome entre as famílias (D-032). Um
comando é uma lista, o programa e os argumentos, e nunca passa por um
shell. Quem precisar de um shell escreve `["sh", "-c", "..."]`, e a
revisão antes de aplicar mostra isso por inteiro.

## Critérios de aceitação

- AC-1. Um manifesto com os campos da tabela abaixo e passos dos três
  tipos é lido e vira um rolê validado.
- AC-2. Um campo que não existe no formato, no manifesto ou num passo, é
  recusado com o nome do campo.
- AC-3. Um `tipo` de passo desconhecido é recusado.
- AC-4. Um manifesto de outra versão do `formato` é recusado com uma
  mensagem que diz a versão dele e a que o `bora` conhece.
- AC-5. Os valores que fogem das regras abaixo vêm todos numa mensagem só,
  cada um com o campo e o motivo.
- AC-6. Nenhum texto que vai para a tela aceita caractere de controle ou
  de inversão do texto. A `descricao` aceita só a quebra de linha e a
  tabulação.
- AC-7. Um manifesto maior que 2 MiB, fora de UTF-8 ou que não é TOML é
  recusado sem derrubar o `bora`.
- AC-9. Um passo com `quando` só vale se o desktop escolhido está em
  `desktop` e a distro da máquina está em `distros`; uma lista que fica
  de fora não restringe. Um `quando` sem nenhuma das duas listas, um
  desktop desconhecido ou uma distro fora das regras é recusado. Um passo
  de pacotes de outra distro não pede os nomes do gerenciador desta.
- AC-10. O desktop vem das sessões de `/usr/share/xsessions` e
  `/usr/share/wayland-sessions`: `gnome*` e `ubuntu*` são o GNOME,
  `plasma*` é o Plasma. Com um deles, o `bora` pergunta se a pessoa
  prefere os aplicativos feitos para ele (`--sim` responde que sim); com
  os dois, pergunta qual (com `--sim`, fica `outro`); sem nenhum, fica
  `outro` sem perguntar. Um rolê sem passo por desktop não pergunta.
- AC-8. `bora esquema` mostra o esquema em JSON Schema (draft 2020-12),
  gerado dos mesmos tipos que leem o manifesto, e a cópia em
  [esquema-do-role.json](esquema-do-role.json) é conferida contra o
  código a cada teste.

### As regras de cada campo

| Campo | Regra |
| --- | --- |
| `formato` | `1` |
| `id` | De 1 a 40 caracteres: `a-z`, `0-9` e hífen, sem hífen nas pontas nem dois seguidos |
| `nome` | Uma linha de até 60 caracteres |
| `resumo` | Uma linha de até 120 caracteres |
| `descricao` | Até 10 000 caracteres, várias linhas |
| `distros` | De 1 a 50; `id` e `versao` com as letras que o `os-release(5)` permite; sem `versao`, vale qualquer versão |
| `adaptado_para` | Opcional, até 50, com a regra de `distros`; só com ele `distros` pode ficar vazia. É a marca de não validado, que o `bora` escreve ([F-050](F-050-ajuste-com-ia.md)) |
| `responsavel` | Opcional, uma linha de até 60 caracteres; o `bora promover` o escreve ([F-055](F-055-promover-role.md)) |
| `requisitos.arquiteturas` | Ao menos uma, como o `uname -m` escreve |
| `requisitos.memoria_mib`, `disco_mib` | Inteiros; zero ou ausentes quando não importam |
| `passos` | De 1 a 200 |
| `descricao` de um passo | Uma linha de até 120 caracteres |
| `pacotes` | Ao menos um gerenciador com nomes; até 200 por gerenciador; cada nome em letras, números e `@._+-` (maiúsculas valem, como em `NetworkManager-tui` do Fedora), começando por letra ou número, para nunca virar uma opção do gerenciador, e sem hífen no fim, que o apt lê como "remova" |
| `caminho` | Absoluto ou começando por `~/`; com nome de arquivo; sem trecho vazio, `.` ou `..`; até 4096 bytes |
| `conteudo` | Até 1 MiB |
| `modo` | Até `0o777`, sem setuid, setgid nem sticky; `0o644` quando ausente |
| `aplicar`, `conferir`, `desfazer` | O programa e até 100 argumentos, sem caractere de controle |
| `quando` | Ao menos uma das listas; `desktop` com `gnome`, `plasma` ou `outro`; `distros` com a regra de `distros` |

## Fora deste item

- Criar e adaptar um rolê com o `bora`: é a
  [F-050](F-050-ajuste-com-ia.md).
- O catálogo, a lista de rolês e a soma de verificação de cada um (P2).
- Um passo que roda como outra pessoa, e não como root: nenhum rolê pediu
  ainda. Hoje o arquivo na pasta pessoal já nasce com o dono certo.
- Um passo de serviço (systemd) próprio: o `comando` cobre, e um tipo novo
  entra quando o terceiro rolê precisar do mesmo comando.

## Como é conferido

Os testes de `src/role.rs` (`f010_`, `f011_`, `f018_`, `d049_`) cobrem
AC-1 a AC-10, com entradas quebradas e aleatórias; os de `tests/cli.rs` leem um
rolê fora do formato do disco e o esquema pelo binário.

## O que foi assumido

- O manifesto é TOML, o esquema é JSON Schema gerado dos tipos em Rust,
  e o `bora` ganha as dependências que fazem isso (D-039).
- Os passos são de três tipos que sabem desfazer, e o comando não passa
  por shell (D-040).
- Um passo vale por desktop e por distro com `quando`, e o desktop vem
  das sessões instaladas e da resposta da pessoa (D-049, confirmada pelo
  Brahm). O registro guarda o desktop escolhido, e o `conferir` usa o da
  aplicação que o desfazer voltaria, se for do mesmo rolê; sem ela,
  pergunta (B-014).

## Perguntas para o Brahm

Nenhuma.
