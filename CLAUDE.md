# pptsx — engine TSX → PPTX

Spec do produto: `docs/spec.md`. Organização do trabalho: `docs/work/README.md`. Próximos marcos: `docs/work/milestones/ROADMAP.md`.

**O motor é o `packages/pptsx-rs` (Rust), e é o único.** Um binário só, sem Node nem `npm` no fluxo de quem usa ou cria um design system. O pacote em TypeScript que foi a referência original (`packages/pptsx`, `packages/ds-kit` e o `ds-base` como pacote Node) saiu do repositório em dez/2026: está no histórico do git (até `6d6c79d`) e os marcos e relatórios de `docs/work/` que o citam são história.
Mapa dos módulos: `packages/pptsx-rs/README.md` ("Como funciona").

Repositório: `packages/pptsx-rs` (o motor, workspace Cargo na raiz) e `examples/` (decks e design systems escritos em TSX, que o binário executa): `core/` (só primitivas), `readme/`, `ds-base/` (o DS de exemplo dos decks dourados), `gallery/` (seis DS) e `third-party-ds/`. O `@pptsx/ds-kit` é o de `packages/pptsx-rs/assets/ds-kit/` e o `@pptsx/ds` (o DS neutro que o `init` usa) é o de `packages/pptsx-rs/assets/ds/`, os dois embutidos no binário. **Se uma funcionalidade só faz sentido com uma marca, não entra no núcleo**; se o núcleo precisa do nome de um componente, falta um gancho. Os DS usam só a API pública de `pptsx` e do `@pptsx/ds-kit`.

## Regras invioláveis

- **Só edite os arquivos/pastas que a sua tarefa possui** (coluna "Dono" no marco). Outros agentes trabalham em paralelo.
- A lógica pura leva testes unitários no próprio arquivo (`#[cfg(test)]`), escritos por quem escreve o código; os de ponta a ponta ficam em `packages/pptsx-rs/tests/`.
- Antes de concluir: `cargo build --release`, `cargo clippy --release --all-targets -- -D warnings` e `cargo test` sem erro.
- Os arquivos de `packages/pptsx-rs/assets/` são os originais (`agent-guide.md`, `schema.generated.ts`, `pptsx-types/`, `ds-kit/`, `ds/`): o `build.rs` não copia nada de fora do crate, edite-os ali.
- As fixtures de `packages/pptsx-rs/fixtures/` são regressão estática do `cargo test` (a saída do antigo motor em TS, gravada uma vez; os decks ficam em `examples/`, pelo `deck.txt` de cada uma). Não há como regravá-las: se um teste dourado quebrar, investigue a regressão, não edite a fixture para escondê-la.
- **O binário não depende de Node.** Nada no fluxo de quem usa ou cria um DS pode pedir `npm install`, `npx` ou `node_modules`: `pptsx` e `@pptsx/ds-kit` são módulos do binário, os tipos do editor saem de `pptsx-rs init`/`types`, a skill de `pptsx-rs skill`.

## Convenções de código

- Rust 2024 no motor (`cargo clippy -- -D warnings` limpo). Nos decks e nos DS: TypeScript ESM, imports relativos com extensão `.ts` (`import { x } from './y.ts'`).
- Programação funcional: funções puras, dados `readonly`/imutáveis, sem classes salvo necessidade real (ex.: erro customizado).
- Early return e guard clauses; nada de `if` aninhado profundo. Funções pequenas com um propósito.
- Toda etapa do pipeline é pura: árvore entra, árvore sai. IO (ler arquivo, fonte, imagem) só nas bordas (`main.rs` e os `run` de cada comando).
- Dependências externas injetadas, nunca importadas no meio de uma função pura.
- Design patterns só onde encaixam: Strategy (medidores de texto, políticas de overflow), tabela de despacho por `kind` (emissores), Factory (`definePrimitive`, `create*`).
- Padrões numéricos e de props têm um lugar só (constantes nomeadas no módulo dono); nunca repita números mágicos.
- Unidade interna: pt (1 pol = 72 pt). Conversão para polegadas só no emissor PPTX; para px só no preview.
- Identificadores em inglês; comentários em português e só para explicar o **porquê**.
- `pub` só no que outro módulo usa.

## Comandos

- `cargo build --release` — o binário (`target/release/pptsx-rs`); `cargo test` e `cargo clippy --release --all-targets -- -D warnings` na raiz
- `target/release/pptsx-rs build <deck.tsx> --size 16x9,4x3 --out dist/` — `.pptx`, PNGs e diagnósticos; `check --json` só diagnostica
- `target/release/pptsx-rs init <pasta> [--ds <caminho|pacote>]` e `types <pasta>` — pasta de deck e tipos do editor, sem npm
- `target/release/pptsx-rs skill --ds <pasta do DS> --name <nome> --out <pasta>` — a skill autocontida (binário + DS)
- `scripts/keynote-export.sh <arquivo.pptx> <pasta-saida>` — exporta slides via Keynote (validação visual real)
- `scripts/validacao-dono.sh` — os decks da lista do dono em `dist/validacao/`, para abrir no PowerPoint
