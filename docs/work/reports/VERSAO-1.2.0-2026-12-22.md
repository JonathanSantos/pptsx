# Versão 1.2.0: o que entrou, como foi conferido e o que ficou

22 de dez. de 2026 · sobre `6d6c79d` mais o trabalho de 23/11 a 02/12, ainda sem commit. O pptsx passa a ser só o binário em Rust que interpreta o TSX, por decisão da pessoa: mais rápido e mais prático de compartilhar entre máquinas.

## Corrigido

Cada falha foi reproduzida antes e tem teste em `tests/reliability.rs`; os testes falham no binário anterior.

| Falha | Correção |
|---|---|
| PNG, overview ou `diagnostics.json` que não grava saía com código 0 | erro com o caminho e código 1; o resto do build sai |
| O MCP `build` devolvia o relatório do build anterior | relatório antigo sai do caminho antes; sem um novo, os diagnósticos vêm do `check` e a lista de arquivos vem vazia |
| JSON inválido no MCP `build` com acento decomposto no caminho | texto escapado como JSON |
| O MCP `preview` ignorava `params` | repassa ao build |
| `--watch` não via dados, imagens, módulos com `--each` nem o conserto de uma config quebrada | a avaliação anota tudo o que leu, mesmo quando falha |
| `localeCompare` por código de caractere, `normalize` sem efeito, grupos com nome ausentes na regex | `src/js/collate.rs` (três níveis, como na raiz do CLDR), `unicode-normalization`, `match.groups` e `$<nome>` |
| Ajuda do `skill` incompleta; Rust mínimo errado no README | ajuda com as flags; `rust-version = "1.97"` no `Cargo.toml` |

## Desempenho

Mac arm64 de 8 núcleos, processo inteiro, mediana, `build` com PNGs.

| | antes | agora |
|---|---:|---:|
| `ds-base/demo`, 16x9 e 4x3 | 178 ms | 94 ms |
| 100 slides, 16x9 | 1379 ms | 836 ms |
| 100 slides, memória | 793 MB | 198 MB |
| binário | 6,7 MB | 7,7 MB |

## Conferido

- 255 testes (172 unitários e 83 de ponta a ponta), clippy sem avisos e os passos de fumaça do `ci.yml` no macOS.
- Binário novo contra o anterior nos decks de `examples/`: `.pptx`, PNG e diagnósticos idênticos (3.649 arquivos), `lint --json` idêntico, PDF igual a não ser pelo campo com a versão do programa.
- Tipos do editor com o TypeScript 5.9 (instalado em outro projeto da máquina): o deck do `init`, os exemplos e o da spec passam.

## Não conferido

- **Linux e Windows:** nada disto rodou lá. O CI só roda no push.
- **PowerPoint, Google Slides e Acrobat:** ver `../VALIDACAO-DONO.md`. Os itens 1.24 a 1.27 também não foram abertos no Keynote.

## Limites conhecidos

- O idioma passado ao `localeCompare` não muda a ordem: o `ñ` do espanhol e as letras nórdicas seguem a ordem geral.
- Mudanças salvas durante um rebuild do `--watch` só contam na próxima.

## Restos do motor antigo

- **Tirados, a pedido da pessoa:** 133 dos 165 `.d.ts` de `assets/pptsx-types/` (180 KB), que descreviam o interior do motor em TS e iam para todo projeto novo. Sem eles, o TypeScript dá as mesmas mensagens nos decks, nos DS e nos exemplos. Um teste em `types.rs` acusa tipo que ninguém importa e import sem arquivo.
- **Ficaram, só no repositório:** os `LOG*.md` de `examples/`, que são registro de sessões, e os SVGs de `docs/readme/brand/` que nenhum documento usa.

## Para a 1.3

1. Texto alternativo em imagem, gráfico e tabela, e título semântico nos slides (8 de 419 nos exemplos; nenhum no deck do `@pptsx/ds`).
2. `schema` do MCP sem argumento devolver um índice (hoje são cerca de 47 mil tokens); `diagnose` e `lint` rodarem o motor uma vez.
3. Dividir a função `run` do `main.rs` num núcleo puro e a gravação.
4. Fixtures próprias do Rust, que possam ser regravadas com revisão.
5. Overview montado dos PNGs prontos; SVG só dos slides pedidos no `--only` e no `preview` do MCP.
6. `toLocaleString` com opções (`currency`, casas) funcionar ou dar erro, em vez de ignorar.
