# Marca

> A marca são pegadas de pinguim nas cores laranja do GNOME; as instruções, os logotipos e os ícones estão em `marca/`, e o site usa cópias feitas na montagem (D-009, D-027).

Tags: marca, site, design
Updated: 2026-12-02

## What we know

A fonte das regras é o [`marca/README.md`](../../marca/README.md). O que
mais importa para quem mexe no site ou no README:

- **O conceito.** O pinguim é o Linux, e a pegada é o rolê e os passos que
  o `bora` segue, com um jeito de voltar. Não há mascote: nada de desenhar
  o pinguim.
- **As cores** são as da paleta do GNOME. O laranja `#ff7800` é o da
  pegada. Para texto de tamanho normal em fundo claro, o laranja com
  contraste suficiente é o `#c64600`; em fundo escuro, o `#ffa348`. O
  texto escuro é `#241f31`, que também é o fundo do tema escuro.
- **O fundo claro do site** é o gradiente da imagem social,
  `linear-gradient(165deg, #fff6ec 30%, #ffe6cc)`. Ele não está escrito no
  README da marca: vem do `marca/ferramentas/social.js`.
- **A letra** é a Inter, com a Inter Display em negrito nos títulos. O
  site usa a Inter de quem a tem instalada e a fonte do sistema de quem
  não tem, sem baixar fonte.
- **O logotipo** não é esticado, girado nem recolorido, e pede um respiro
  de meia pegada em volta. Abaixo de 160 px de largura entra só a pegada
  ou o ícone.
- **O identificador do aplicativo** é `br.com.brahm.Bora`. Ele é o nome
  dos arquivos de ícone e não pode mudar depois da primeira versão.
- **O tom do site** não está na pasta da marca. Ele vem do briefing:
  linguagem clara, objetiva e didática, sempre com bom humor (D-008).

A pasta `marca/` foi copiada, sem mudanças, da pasta local do projeto no
computador `defiant` do Brahm, em 2026-12-02. A única linha alterada foi a
que dizia onde o site mora. Os arquivos são gerados por
`marca/ferramentas/`, que precisa da Inter instalada e do Playwright; o CI
não roda essas ferramentas.

## Why it is so

O site segue a marca por D-009. A marca mora no repositório por D-027,
para o site e o README não dependerem de uma pasta do computador de uma
pessoa.

## Related

- [Glossário](glossary.md)
- [GitHub](github.md)
