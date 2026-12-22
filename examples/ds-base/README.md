# ds-base: o design system de exemplo

Um design system completo sobre o pptsx, feito só com a API pública de `pptsx` e do `@pptsx/ds-kit` (os dois são módulos do binário). É a referência de quem cria o próprio DS e o DS dos decks de regressão do motor (`packages/pptsx-rs/fixtures/`).

| pasta | o que tem |
|---|---|
| `src/` | `tokens.ts`, `theme.ts`, `layouts/` (capa, conteúdo, encerramento), `components/` (`Bullets`, `KpiCard`, `KpiRow`, `TwoColumn`), `rules.ts` (regras de marca do lint), `guide.ts` e `ds.ts` (o manifesto) |
| `guide/` | o guia de cada componente, em `.md`, que o DS entrega ao MCP e à skill |
| `fixtures/` | os casos de catálogo dos componentes |
| `fonts/inter/` | a Inter (OFL), usada pelos decks de texto e pela galeria |
| `examples/` | os decks: `demo`, `charts`, `showcase`, `long-list` (os quatro dourados), `dados/`, `texto/`, `diagrams/`, `arquivo/`, `gallery/` |

## Usar

Na raiz do repositório, com o binário compilado (`cargo build --release`):

```bash
target/release/pptsx-rs build examples/ds-base/examples/demo.tsx --size 16x9,4x3 --out dist/demo
```

```bash
target/release/pptsx-rs init meu-deck --ds examples/ds-base
```

```bash
target/release/pptsx-rs skill --ds examples/ds-base --name ds-base --out dist/skill-ds-base
```

Os decks daqui importam o DS pelo caminho (`../src/index.ts`). Para o editor achar os tipos: `target/release/pptsx-rs types examples/ds-base`.

> [!NOTE]
> O `src/schema.generated.ts` foi gerado por uma ferramenta em Node que saiu do repositório junto com o motor em TS; hoje é um arquivo estático. O binário lê as props de um DS direto dos tipos quando não há schema.
