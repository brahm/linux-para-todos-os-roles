# F-055: promover um rolê adaptado

## Objetivo

Um rolê adaptado com uma IA que rodou bem na máquina da pessoa pode deixar
de ser "não validado". Ela o promove a compatível com a distro em que ele
rodou, e fica marcada como responsável por ele (D-064).

## O comando

`sudo bora promover ./meu-role` lê o rolê da pasta, procura no registro a
aplicação dele, confere os passos, pergunta o nome do responsável, pede a
confirmação e troca o `role.toml`. Ele precisa do `sudo` porque só o root
lê o registro do que rodou. Ele não aplica nada.

## Critérios de aceitação

- AC-1. Um rolê sem a marca de não validado é recusado.
- AC-2. Só passa um rolê com uma aplicação completa e não desfeita nesta
  máquina, igual ao arquivo de agora. O registro guarda a soma do rolê
  aplicado, e um rolê editado depois precisa ser aplicado de novo.
  O disco livre não conta: o rolê já usou o dele.
- AC-3. Todos os passos precisam conferir na hora. Senão, a lista dos que
  faltam aparece, e nada muda.
- AC-4. O nome sugerido é o da conta de quem chamou o `sudo`, e a pessoa
  pode escrever outro. O comando avisa que o nome fica no arquivo. Só `s`
  ou `sim` gravam, e não existe `--sim`.
- AC-5. O rolê promovido fica sem a marca, com a distro da máquina como a
  única validada e com o `responsavel`. O nome aparece no `menu` e antes
  de aplicar.
- AC-6. O id de um rolê do catálogo é recusado, sem usar a rede.
- AC-7. A escrita recusa link simbólico, e o arquivo fica com quem chamou
  o `sudo`.

## Fora deste item

- Provar a outra pessoa que o teste aconteceu. O arquivo não é assinado: o
  nome diz quem responde, e não garante quem escreveu.
- Mandar o rolê promovido para o catálogo. O caminho é um pull request, com
  a validação do projeto.
- Guardar os comentários do arquivo: o `bora` escreve o rolê de novo.
- Dizer em que desktop o rolê rodou. Os passos de outro desktop não foram
  testados, e a distro vale para o rolê inteiro.
- Juntar as distros de promoções diferentes num rolê só.

## Como é conferido

Os testes `f055_` de `src/cli.rs` e `tests/cli.rs`, e o
`tests/conteiner/testar.sh`, que ajusta, aplica e promove um rolê em cada
distro do MVP (AC-2, AC-5 e AC-7).

## O que foi assumido

- O nome do comando, o que ele exige do registro, a distro única e a
  pergunta do nome (D-065).

## Perguntas para o Brahm

Nenhuma.
