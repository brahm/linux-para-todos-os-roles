# Verificação

Contra o que o trabalho do Linux para todos os rolês é conferido, onde, e
como o resultado fica registrado. "Parece certo" não é conferência.

## As referências

O projeto não copia um produto existente, então quase nada tem uma
referência pronta. O que não tem referência ganha critérios de aceitação
numa página de [specs](specs/README.md) antes do código.

| Referência | Usada para | Onde roda |
| --- | --- | --- |
| A especificação do item, em `docs/specs` | O comportamento do `bora` e de cada rolê | CI, pelos testes que citam o critério |
| Uma máquina de verdade de cada distro validada: o Ubuntu LTS mais novo, o Debian estável, o Fedora mais novo e o Arch Linux (D-032), em x86_64 (D-035) | As três operações de um rolê: aplicar, conferir e desfazer | Contêiner no CI a cada pull request e máquina virtual antes de uma versão (C-010, C-011, a partir de P2) |
| Os arquivos que o próprio Linux documenta: `os-release(5)`, `proc(5)` | O que o inventário lê | CI, com cópias desses arquivos tiradas do Ubuntu e do Debian; as do Fedora e do Arch entram em P2 (R-005, R-006) |
| As instruções da marca, em [`marca/README.md`](../marca/README.md) (D-009) | As cores, o logotipo e as regras de uso no site | À vista, comparando a página com as instruções |
| As regras do GitHub Actions para workflows | O YAML de todo workflow e as actions fixadas por SHA (D-010, D-018) | CI, por `scripts/conferir-workflows.py` |

Quando duas referências discordam, a especificação do item diz qual
vence. Se ela não disser, é uma pergunta para o Brahm.

## Casos de referência

Um caso de referência é uma entrada tirada da referência, mais a saída
que se espera dela. O nome de cada caso cita a linha do inventário que
ele confere, para que um teste que falha aponte para a linha. Os casos
feitos pelo projeto ficam no repositório; material cuja licença proíbe a
cópia nunca entra.

Para um rolê, o caso de referência é uma máquina limpa da distro: o teste
aplica o rolê, confere, desfaz, e compara o estado final com o inicial.
Um rolê só conta como validado para uma distro depois de passar por isso
naquela distro. A versão exata de cada uma é anotada na linha do
inventário quando o rolê é validado.

## Documentos de paridade

Quando um item é conferido à vista (uma página do site contra as
instruções da marca, um menu contra o protótipo aprovado), a comparação é
um documento próprio: o que foi comparado, em qual versão e máquina, em
que dia, o que bateu, o que não bateu e a linha a que pertence. Ele fica
junto dos casos de referência ou linkado na linha do inventário.

## Registro do resultado

A linha do inventário diz como o item foi conferido (`note`) e o estado
dele. Um item só está pronto quando foi conferido contra a referência e
nada pede um segundo olhar (`review` é `-`).
