# GitHub

> O repositório `brahm/linux-para-todos-os-roles` foi criado em 2026-12-02 e usa SHA-256; por isso a `actions/checkout` precisa ser a 6.0.3 ou mais nova, e um clone antigo, em SHA-1, não conversa com ele.

Tags: github, ci, pages, serviço-de-fora
Updated: 2026-12-03

## What we know

**Só o Brahm tem escrita.** Em 2026-12-03 ele confirmou que é a única
pessoa com acesso de escrita ao repositório, e que o ambiente
`github-pages` só aceita publicação da `main`. As pistas de segurança que
dependiam de outra pessoa com escrita caíram para endurecimento; a
resposta muda quando entrar um segundo colaborador (B-005, B-007).

**O repositório é novo.** O Brahm apagou o repositório antigo e criou
outro com o mesmo nome em 2026-12-02. O antigo tinha o `bora` até a versão
0.6.0; nada dele veio para cá além da marca (D-027, D-028). Um ambiente de
agente pode trazer em cache um clone do antigo, com o mesmo endereço em
`origin`. Como reconhecer: o `git ls-remote origin` mostra hashes de 64
letras e o clone tem hashes de 40, ou o push falha com `mismatched
algorithms: client sha1; server sha256` (L-001).

**O formato é SHA-256.** Consequências que já apareceram:

- A `actions/checkout` anterior à 6.0.3 falha ao baixar o repositório. Os
  workflows usam a 7.0.1 (L-002).
- Um clone novo já nasce no formato certo. Um repositório criado à mão
  precisa de `git init --object-format=sha256`.
- Os hashes de commit têm 64 letras. O `scripts/conferir-workflows.py`
  aceita SHA de 40 e de 64 nas actions.
- A revisão automática (`review.yml`, com a `anthropics/claude-code-action`)
  funciona neste repositório. No pull request #1 ela passou sem revisar
  nada, porque o token ainda não existia. O Brahm guardou o token em
  2026-12-02, e no #2 ela rodou de verdade, leu os arquivos e deixou o
  comentário (C-006). O agente não lê o segredo: o sinal de que o token
  existe é o passo "Look for the key" seguir para a revisão em vez de
  avisar que pulou.

**As conferências exigidas.** A lista mora em
`scripts/configurar-github.sh`, que chama o `scripts/setup-github.sh` do
kit: `Review` e os quatro jobs do `checks.yml`. Um teste barra um job novo
que não esteja na lista.

**A regra da `main`.** O Brahm rodou o script em 2026-12-02, e a regra
`agent-kit: main` está ativa (C-005): pull request obrigatório, as cinco
conferências exigidas, nada de apagar a branch nem de reescrever o
histórico. Ela pede a revisão de quem está no `.github/CODEOWNERS`, que é
o Brahm, para mudanças em `.github/` e nos arquivos da revisão. Os pull
requests do agente saem na conta do Brahm, e o GitHub não deixa o autor
aprovar o próprio pull request. Pelo que a regra mostra, um pull request
desses só entra pela exceção que ela dá ao administrador, e o merge feito
pelo agente usa a conta do Brahm. O registro do GitHub que confirmaria
isso não é legível pelo agente. Por isso o agente só faz merge com as
conferências verdes e com o sim do Brahm.

**O que o agente não enxerga.** O ambiente em nuvem não lê os segredos do
repositório nem a configuração do Pages (a API devolve 403), e a rede
dele não chega em `brahm.github.io`. O estado sai dos efeitos: a regra
pela API de `rulesets`, o Pages pelo resultado do workflow `Site` e pela
API de `deployments`, e o token pelo resultado do workflow `Review`. A
página no ar foi lida por uma ferramenta de busca de páginas, de fora do
ambiente.

**O Pages.** Um único workflow publica, o `site.yml`: o site na raiz e o
painel em `/painel/` (D-022). Dois workflows publicando se apagariam, e
por isso o `dashboard.yml` do kit saiu. A origem do Pages precisa estar em
"GitHub Actions" nas configurações do repositório, e está desde
2026-12-02, quando a primeira publicação passou; o ambiente
`github-pages` só aceita publicação a partir da `main`. O endereço é
`https://brahm.github.io/linux-para-todos-os-roles/`, e a página de erro
tem esse caminho escrito nos links.

**As actions.** Todas fixadas pelo SHA do commit, com a versão no
comentário (D-010). Para achar o SHA de uma versão:
`git ls-remote --tags https://github.com/DONO/ACTION`. Numa tag anotada, o
SHA certo é o da linha que termina em `^{}`.

## Why it is so

O repositório novo e o recomeço: o Brahm, em 2026-12-02 (D-020). O
SHA-256 veio da criação do repositório no GitHub, e não de uma decisão do
projeto. A fixação por SHA e a `main` só pelo CI: D-010 e D-018.

## Related

- [Glossário](glossary.md)
- [Marca](marca.md)
- [Painel](painel.md)
