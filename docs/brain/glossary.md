# Glossário

> As palavras do Linux para todos os rolês: o que cada uma quer dizer aqui, e com o que não confundir.

Tags: vocabulário
Updated: 2026-12-02

## What we know

| Palavra | O que quer dizer aqui | Não confundir com |
| --- | --- | --- |
| Rolê | Um roteiro reversível que deixa o computador pronto para um uso. Sabe aplicar, conferir e desfazer (D-002) | Um script de instalação, que só vai e não volta |
| `bora` | A ferramenta de terminal, em Rust, que olha a máquina, baixa o rolê, ajusta se precisar e aplica (D-001) | O projeto inteiro, que se chama Linux para todos os rolês |
| Aplicar | Fazer as mudanças do rolê, anotando cada uma num registro | Instalar: um rolê também configura o sistema |
| Conferir | Olhar a máquina e dizer se cada mudança do rolê está lá | Testar o rolê, que é trabalho do CI |
| Desfazer | Voltar atrás pelo registro do que foi aplicado | Reinstalar o sistema |
| Inventário (da máquina) | O que o `bora` lê do computador: as peças, a distro, os pacotes, os serviços e a rede (D-003) | O inventário do projeto, em `docs/inventory`, que lista o que falta construir |
| Rolê validado | Um rolê que passou por aplicar, conferir e desfazer numa máquina limpa daquela distro (D-032) | Um rolê que alguém rodou e deu certo |
| Ajuste | A adaptação de um rolê não validado para a máquina da pessoa, feita com a resposta de uma IA e confirmada pela pessoa (D-005, D-025) | Uma mudança no rolê do repositório oficial |
| Repositório oficial | De onde o `bora` baixa a lista e os rolês. É este repositório (D-026) | Um repositório de pacotes da distro |
| Caminho automático e caminho manual | As duas formas de o prompt de ajuste chegar à IA: pelo agente local (o MCP do `bora` ou a opção `--agente`) ou por copiar e colar (D-006, D-066) | - |
| Painel | A página de progresso do projeto, gerada pelo Project Kit e publicada em `/painel/` (D-007) | O site, que apresenta o projeto para quem vai usar |
| Project Kit | O modelo de regras, skills e scripts que guarda as decisões, o roteiro, o inventário e o diário (D-017) | O código do `bora` |
| Dono | O Brahm: decide, supervisiona e aprova | Um contribuidor, que propõe |
| Trilha | Um arquivo de `docs/inventory`: `bora`, `roles`, `site` ou `projeto` | Uma fase do roteiro |

## Related

- [O cérebro e o método dele](README.md)
- [GitHub](github.md)
- [Marca](marca.md)
