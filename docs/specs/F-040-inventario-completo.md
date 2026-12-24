# F-040 a F-046: o inventário completo

## Objetivo

O `bora` levanta tudo o que importa da máquina (D-003): o hardware, a
distro e a configuração do sistema, os pacotes, os serviços e a rede. A
pessoa vê o inventário no terminal e pode gravá-lo num arquivo. Um resumo
sem dados sensíveis é o que vai para o ajuste com IA na P5 (fronteira 8 de
[architecture.md](../architecture.md)).

O inventário só lê. Ele não muda nada na máquina e não precisa de root.

## Os comandos

- `bora inventario` mostra o inventário completo em texto.
- `bora inventario --gravar ARQUIVO` grava o inventário completo em JSON.
- `bora inventario --resumo` mostra, em JSON, o resumo que vai para a IA.

## Critérios de aceitação

- F-040 AC-1. O processador traz o modelo, os núcleos e os threads, do
  `/proc/cpuinfo`. Sem o dado (uma máquina ARM não tem `model name`), o
  campo fica vazio, e o resto do inventário sai.
- F-040 AC-2. A memória traz o total e o swap, do `/proc/meminfo`.
- F-040 AC-3. Os discos vêm de `/sys/block`: nome, tamanho, modelo, se é
  rotacional (HD) e se é removível. Dispositivos virtuais (`loop`, `ram`,
  `zram`, `dm-`, `md`) e os de tamanho zero ficam de fora.
- F-040 AC-4. A placa de vídeo vem de `/sys/class/drm/cardN`: o fabricante
  pelo id PCI (Intel, AMD, NVIDIA e as das máquinas virtuais com nome; as
  outras pelo id), o id do dispositivo e o driver em uso.
- F-041 AC-1. A distro sai do `os-release`. Um arquivo que não é UTF-8 é
  lido com o caractere de substituição no lugar dos bytes inválidos, e o
  inventário sai (achado 3 de [audits/2026-12-02.md](../audits/2026-12-02.md)).
- F-041 AC-2. A configuração do sistema traz o kernel, a arquitetura, o
  programa de início (o processo 1), se a máquina iniciou por UEFI, as
  sessões gráficas instaladas, o idioma do sistema (`LANG` do
  `/etc/locale.conf` ou do `/etc/default/locale`), o fuso horário (pelo
  link `/etc/localtime`, ou o `/etc/timezone`) e o nome da máquina.
- F-042 AC-1. Os pacotes vêm de cada banco de pacotes presente: `dpkg`,
  `rpm` e `pacman`, com nome e versão, em ordem de nome. No `dpkg`, só os
  pacotes instalados de fato. Um banco que não existe na máquina fica de
  fora, sem aviso.
- F-043 AC-1. Com systemd, os serviços juntam as unidades carregadas e os
  arquivos de unidade instalados: nome, se está ativo, o estado e se está
  habilitado. Uma instância (`getty@tty1.service`) herda o habilitado do
  modelo. Uma unidade citada que não existe (`not-found`) e os modelos sem
  instância ficam de fora.
- F-043 AC-2. Sem systemd, a lista de serviços fica ausente, com um aviso.
- F-044 AC-1. A rede traz cada interface: nome, tipo (cabo, sem fio,
  loopback ou virtual), estado, endereço MAC e endereços IP. Traz também a
  rota padrão IPv4 (a interface e o gateway; com duas, a de menor
  métrica) e os servidores DNS.
- F-044 AC-2. Sem o comando `ip`, as interfaces saem sem endereços IP, com
  um aviso.
- F-045 AC-1. O arquivo gravado é JSON com `"formato": 1` e a versão do
  `bora` que o gravou. Ele traz tudo o que os critérios acima listam,
  inclusive as listas inteiras de pacotes e de serviços.
- F-045 AC-2. O arquivo nasce com o modo `0600`, pela `arquivos` (que
  recusa link simbólico no caminho). Com `sudo`, o dono é quem chamou o
  `sudo`, e não o root.
- F-045 AC-3. Gravar por cima de um inventário antigo troca o arquivo.
  Um arquivo que já existe e não é um inventário do `bora` fica como está,
  e o comando falha dizendo para escolher outro nome.
- F-045 AC-4. Uma parte que não pode ser lida vira um aviso no inventário,
  e o resto sai. Só a falta do básico de um rolê (o `os-release`, o kernel, a
  memória e o disco livre) faz o comando falhar, como antes.
- F-046 AC-1. O resumo traz só o que ajuda a ajustar um rolê: a distro, a
  arquitetura, o kernel, o processador, a memória, o disco livre, o tipo e
  o tamanho de cada disco, o fabricante e o driver de cada placa de vídeo,
  as sessões gráficas, o programa de início, UEFI, o idioma, quantos
  pacotes tem cada banco, os serviços ativos e os com falha, e quantas
  interfaces de cabo e sem fio existem e se há rota padrão.
- F-046 AC-2. O resumo nunca traz: o nome da máquina, endereços MAC e IP,
  o gateway, os servidores DNS, o fuso horário, os nomes das interfaces (o
  nome de uma interface sem fio pode conter o MAC), o modelo dos discos, a
  lista de pacotes e o que vem depois do `@` no nome de um serviço (como o
  uid em `user@1000.service`).

## Fora deste item

- Flatpak e Snap: o MVP instala só dos repositórios oficiais (D-050). Eles
  entram quando um rolê usar um deles.
- O número de série dos discos e o `machine-id`: o inventário não os lê.
- O uso do resumo no prompt: é a P5 (F-050).

## Como é conferido

- Os testes `f040_*` a `f046_*` de `src/inventario.rs` e dos módulos de
  `src/inventario/`, com cópias dos arquivos do sistema e das saídas dos
  comandos, e `f045_*` de `tests/cli.rs`, que roda o binário.
- O dono do arquivo com `sudo` (F-045 AC-2) e a leitura do banco de
  pacotes de cada distro (F-042 AC-1): `tests/conteiner/testar.sh`, como
  root, numa imagem de cada distro do MVP.
- O teste `f046_o_resumo_nao_leva_dado_sensivel` monta um inventário cheio
  de dados sensíveis e confere que nenhum aparece no resumo.

## Decisões assumidas

- Os três modos do comando, o formato JSON e o modo `0600` do arquivo
  (D-058).
- O que entra no resumo e o que fica fora (D-059).
- Os pacotes vêm dos bancos presentes na máquina, e não do gerenciador da
  distro, para o inventário não depender do `role` (D-058).

## Perguntas

Nenhuma.
