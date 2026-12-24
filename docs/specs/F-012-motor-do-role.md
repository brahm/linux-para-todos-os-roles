# F-012 a F-017: aplicar, conferir e desfazer um rolê

## Objetivo

Aplicar, conferir e desfazer são o coração do projeto (D-002) e o que mais
pode estragar a máquina de alguém. Esta página diz como o `bora` faz as
três operações num rolê lido do disco, o que ele confere na máquina antes,
como guarda o necessário para voltar atrás, como protege a pasta pessoal
de quem chamou (D-010) e como a pessoa escolhe, revisa e confirma.

## Os comandos

| Comando | O que faz | Precisa de root |
| --- | --- | --- |
| `bora menu PASTA` | Lista os rolês da pasta, mostra a descrição e pergunta se aplica ou confere | Só para aplicar |
| `bora aplicar ROLÊ [--sim]` | Confere a máquina, mostra o que vai mudar, pede confirmação e aplica | Sim |
| `bora conferir ROLÊ` | Confere cada passo e mostra o resultado | Não |
| `bora desfazer [--sim]` | Mostra o que vai voltar, pede confirmação e desfaz a aplicação mais recente | Sim |
| `bora esquema` | Mostra o esquema do rolê | Não |

`ROLÊ` é a pasta do rolê ou o próprio `role.toml`. O `--sim` responde à
confirmação, para scripts e testes.

## Critérios de aceitação

### A máquina (F-017)

- AC-1. O inventário básico traz a distro (`ID`, `VERSION_ID`,
  `ID_LIKE`), a arquitetura da máquina pelo `uname`, e não a do binário,
  a memória total e o espaço livre em `/`.
- AC-2. Antes de aplicar, o `bora` recusa o rolê, com uma frase por
  motivo, quando a distro não está entre as validadas (D-041), quando a
  arquitetura não está na lista, quando falta memória ou disco, quando o
  gerenciador de pacotes da distro é desconhecido, e quando um passo de
  pacotes não diz os nomes para o gerenciador da máquina.
- AC-3. O gerenciador vem do `ID` e, se ele não disser, do `ID_LIKE`:
  `debian` e `ubuntu` usam o apt; `fedora`, `rhel` e `centos`, o dnf;
  `arch`, o pacman.

### Aplicar (F-012)

- AC-4. Aplicar exige root e mostra, antes de pedir confirmação, uma
  linha por passo com o que vai mudar nesta máquina: os pacotes e o
  gerenciador, o caminho real do arquivo e as permissões, o comando
  inteiro. Só `s` ou `sim` confirmam; Enter, outra resposta ou o fim da
  entrada não mudam nada.
- AC-5. Os passos rodam na ordem. O registro da aplicação é gravado antes
  de cada passo mudar a máquina, com o que o desfazer vai precisar: os
  pacotes que ainda não estavam instalados, a cópia do arquivo que
  existia (com as permissões e o dono), o conteúdo escrito, e o comando
  que desfaz.
- AC-6. Um passo de pacotes só instala o que falta. No apt, roda
  `apt-get update` antes, com `DEBIAN_FRONTEND=noninteractive`. Antes de
  gravar o passo, cada nome que falta precisa ter uma ficha com o nome
  exato (`apt-cache show`, `dnf info`, `pacman -Si`), porque o `apt-get`
  lê como expressão regular um nome com `.` ou `+` que não existe
  (S-011). Depois do install, cada nome precisa estar instalado, ou o
  passo falha (B-012). O install não traz os pacotes recomendados:
  `--no-install-recommends` no apt e `--setopt=install_weak_deps=False`
  no dnf; o pacman já não instala as dependências opcionais (D-051).
- AC-7. Um arquivo que já existia mantém o dono. Um arquivo que já
  existia com setuid, setgid ou sticky não é trocado, e o passo falha
  antes de mexer nele: o desfazer não devolveria esses bits (B-011). Um
  arquivo novo na pasta pessoal, e as pastas criadas para ele, ficam com
  a pessoa que chamou o `sudo`; fora dela, com o root.
- AC-8. O primeiro passo que falha para a aplicação. O registro fica como
  interrompido, e a mensagem diz como voltar: `sudo bora desfazer`. Se
  parou antes de mudar qualquer coisa, a aplicação fica como desfeita,
  para não tomar a vez da anterior no desfazer.
- AC-9. Só um `bora` aplica ou desfaz por vez; o segundo é recusado com a
  explicação.

### Conferir (F-013)

- AC-10. Conferir não muda nada, não precisa de root e não usa o
  registro: confere o rolê como ele está escrito. Cada passo sai como
  `certo` ou `falta`, com o que está diferente (os pacotes que faltam, o
  arquivo que não existe, tem outro conteúdo ou outras permissões, o
  comando que diz que não está aplicado). Sai com 1 quando algum falta.
  Com sudo, os comandos de conferir do rolê rodam na conta de quem chamou
  o sudo, sem os grupos do root e com o `HOME` dela: eles não passam por
  revisão nem confirmação. Num shell de root sem sudo (su, doas, login de
  root), eles rodam como `nobody`, nunca como root (S-010). Nos dois
  casos rodam numa sessão nova, sem o terminal do bora, para não poderem
  digitar nele (`S-013`).

### Desfazer (F-014)

- AC-11. Desfazer exige root, pega a aplicação mais recente que não foi
  desfeita, mostra o que vai fazer e pede confirmação. Sem aplicação, diz
  isso e sai com 0. Se outro `bora` gravou uma aplicação nova entre a
  revisão e a trava, nada é desfeito e a mensagem pede para revisar de
  novo.
- AC-12. Os passos são desfeitos do último para o primeiro: remove só os
  pacotes que o passo instalou e que ainda estão lá, e só depois de um
  ensaio (`dpkg --dry-run --remove`, `rpm -e --test`, `pacman -Rsp`)
  mostrar que nenhum outro pacote depende deles, porque o apt e o dnf
  levariam junto o que a pessoa instalou depois. Se algum depende, os
  pacotes ficam instalados, com um aviso, e a pendência vai para o
  registro (D-044). Só a recusa por dependência, lida na saída do ensaio
  em `LC_ALL=C`, conta: outra falha (uma trava do dpkg) deixa o passo no
  registro para tentar de novo; devolve o arquivo
  antigo com as permissões e o dono, ou apaga o que foi criado; roda o
  comando de desfazer.
- AC-13. Um arquivo que mudou depois do rolê fica como está, com um aviso
  que diz onde está a cópia do que existia antes. Apagá-lo perderia o
  trabalho de alguém.
- AC-14. Um passo que falha não para os outros. Ele fica no registro, a
  mensagem diz qual e por quê, e um novo `desfazer` tenta de novo. A
  mensagem usa o número do passo no rolê, o mesmo em toda tentativa
  (B-011).
- AC-15. Uma pasta de aplicação sem registro, de um `bora` que caiu antes
  de gravar o primeiro, é pulada. Desfazer duas vezes desfaz as duas últimas aplicações, da mais
  nova para a mais velha.

### A pasta pessoal (F-015)

- AC-16. Toda leitura e escrita de arquivo em nome de um rolê, e do
  registro, abre o caminho trecho a trecho a partir de `/`, sem seguir
  link simbólico. Um link em qualquer trecho, inclusive no próprio
  arquivo, é recusado antes de qualquer escrita. Não existe intervalo
  entre conferir e abrir.
- AC-17. O `bora` recusa ler, como cópia, um arquivo com mais de um nome
  (link físico), o que não é arquivo comum e o que passa de 16 MiB.
- AC-18. O arquivo novo é escrito com outro nome na mesma pasta e só
  então toma o lugar do antigo: quem lê vê o antigo ou o novo, nunca a
  metade.

### Os menus (F-016)

- AC-19. `bora menu PASTA` lista, numerados e em ordem de pasta, os
  rolês com o nome e o resumo. Um rolê que não passa na validação
  aparece como recusado, e escolhê-lo mostra o motivo.
- AC-20. Escolher um rolê mostra a descrição completa, onde foi validado,
  o número de passos e o que impede o rolê nesta máquina. Depois o menu
  pergunta se aplica ou confere, e volta à lista.
- AC-21. Enter sem número, ou o fim da entrada, sai do menu. Um número
  fora da lista pergunta de novo, dizendo o intervalo.
- AC-22. Os menus são linhas de texto, sem cor e sem desenhar a tela:
  funcionam por SSH, com leitor de tela e por pipe. Nada que veio de fora
  sem validação (nome de pasta, mensagem de erro que cita o manifesto)
  vai para a tela com caractere de controle.

## O registro

Fica em `/var/lib/bora`, com permissão `0o700`, porque guarda cópias de
arquivos da pessoa. Cada aplicação ganha uma pasta numerada,
`aplicacoes/000001`, com o `registro.json`, a cópia de cada arquivo
trocado (`copia-N`) e o conteúdo escrito (`escrito-N`), que o desfazer
compara para saber se alguém mexeu no arquivo depois. O registro tem
`formato = 1`; um registro de outro formato é recusado com a mensagem.
Desfeita, a aplicação continua no registro, marcada como desfeita.

## Fora destes itens

- Baixar o rolê do catálogo e escolher entre os rolês do catálogo (P2): o
  menu de hoje lê uma pasta.
- Ajustar com IA um rolê não validado para a distro, que o `bora` recusa
  (D-041): é a [F-050](F-050-ajuste-com-ia.md).
- Apagar as pastas vazias que um passo de arquivo criou: o desfazer apaga
  o arquivo e deixa a pasta.
- Limpar o registro antigo: ele cresce uma pasta por aplicação.
- Desfazer uma aplicação que não é a mais recente.

## Como é conferido

- Os testes de `src/executor.rs` aplicam, conferem e desfazem um rolê com
  os três tipos de passo numa pasta temporária, com um sistema de pacotes
  falso (AC-4 a AC-15), incluindo um link na pasta pessoal (AC-16).
- Os de `src/arquivos.rs` cobrem AC-16 a AC-18, com links no meio e no
  fim do caminho, link físico, pasta e arquivo grande.
- Os de `src/role.rs` (`f017_`) e `src/inventario.rs` cobrem AC-1 a AC-3;
  os de `src/menus.rs` e `tests/cli.rs`, AC-19 a AC-22.
- À mão, em 2026-12-09, num Ubuntu 24.04 x86_64 (o contêiner da sessão de
  desenvolvimento): um rolê com o pacote `sl`, um arquivo em `~/` e um
  comando foi conferido, aplicado, conferido, desfeito e conferido de
  novo; com `SUDO_UID` de uma conta comum, o arquivo e as pastas criadas
  ficaram com ela; com `~/.config` trocado por um link para `/etc`, o
  passo foi recusado e nada foi escrito em `/etc`. A validação nas quatro
  distros é a da P2 (C-010, C-011).
- A cada pull request, `tests/conteiner/testar.sh` aplica, confere e
  desfaz de verdade, como root, um rolê com um passo de cada tipo, num
  contêiner do Ubuntu 24.04 e 26.04, do Debian 13, do Fedora 45 e do
  Arch (C-010), e confere que um nome de pacote inexato (`tre.e`) é
  recusado antes de instalar.

## O que foi assumido

- Um rolê não validado para a distro é recusado até o ajuste com IA
  existir (D-041).
- A checagem de link simbólico vale para toda escrita do `bora`, e não só
  dentro da pasta pessoal; o registro fica em `/var/lib/bora` e o
  desfazer não apaga o que mudou depois do rolê (D-042).

## Perguntas para o Brahm

Nenhuma.
