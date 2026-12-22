# Como o trabalho é organizado

```
docs/
├── spec.md                 # o quê (produto)
└── work/
    ├── README.md           # este arquivo: como (processo)
    ├── CONTRACTS.md        # histórico: contratos do motor antigo e a origem das regras de comportamento
    ├── BOARD.md            # status de todas as tarefas (única fonte de status)
    ├── milestones/        # tarefas refinadas, dependências e ondas paralelas
    └── reports/            # relatórios dos agentes de validação (Mx-visual.md)
```

Contratos em código: os tipos e o guia de `packages/pptsx-rs/assets/`. Convenções: `CLAUDE.md`.

## Papéis

| Papel | Quem | Faz | Não faz |
|---|---|---|---|
| Orquestrador | sessão principal | contratos, divisão de tarefas, integração, revisão, commits, conversa com o dono | — |
| Coder | subagente Opus | implementa os módulos que possui, com os testes unitários no próprio arquivo | módulos de outros |
| Tester | subagente Opus | escreve os testes de ponta a ponta em `packages/pptsx-rs/tests/`, a partir do comportamento descrito no guia | código de `src/` |
| Visual | subagente Opus | gera o build, inspeciona PNGs (nativo e Keynote), escreve `reports/Mx-visual.md` | código |

## Fluxo de um marco

1. **Refinar** — orquestrador revisa `milestones/Mx.md`, ajusta contratos se preciso.
2. **Onda A (paralela)** — coders (um por pasta) + tester, ao mesmo tempo. Ninguém compartilha arquivo.
3. **Integração** — orquestrador (ou coder dedicado) liga as peças em `main.rs`, roda `cargo build --release`, `cargo clippy` e `cargo test`, despacha correções para o dono do módulo.
4. **Validação visual** — agente visual roda o build e reporta.
5. **Gate** — orquestrador atualiza BOARD, faz commit `feat(mx): ...` e **para para mostrar ao dono**.

## Regras de paralelismo

- Uma pasta tem um único dono por onda. A coluna **Dono** de cada tarefa lista exatamente os caminhos que ela pode editar.
- Dependência entre tarefas da mesma onda só via contrato (os tipos do modelo), nunca via código ainda não escrito.
- Teste que falha por divergência de interpretação do contrato: o orquestrador decide quem está certo e corrige o contrato **ou** o código/teste.

## Validação visual

- Preview nativo: `dist/<deck>.<size>.overview.png` e `dist/<deck>.<size>/slide-NN.png`.
- Renderizador real: `scripts/keynote-export.sh dist/x.pptx dist/keynote/x` (abre o Keynote via AppleScript e exporta PNGs).
- PowerPoint: só o dono valida (go/no-go do M3).

## O que entra no núcleo (M17)

O repositório tem o motor em `packages/pptsx-rs` (com o `@pptsx/ds-kit` embutido em `assets/ds-kit/` e o `@pptsx/ds` em `assets/ds/`) e o DS de exemplo em `examples/ds-base`. Os marcos M1–M19 citam pacotes em TypeScript, `npm` e `pptsx-ds`: são história de um motor que saiu do projeto.

- **Critério:** se uma funcionalidade só faz sentido com uma marca, **não entra no núcleo**. Tokens, tema pronto, layouts de slide e componentes são de um DS. O núcleo tem primitivas, CSS, layout, ajuste, diagnósticos, arquivo PPTX (inclusive o *contrato* `Theme` e `defineLayout`, que são recursos do arquivo), CLI, lint da engine, preview, MCP e os ganchos.
- **Gancho, não exceção:** se o núcleo precisa saber o nome de um componente para funcionar, falta um gancho genérico (`defineComponent`, `LintRule`, `renderFragment`, `defineDs`…). Um DS nunca importa `pptsx/src/...`; o que ele precisar e for genérico vira API pública do núcleo (como `mapResponsive`, `toHexColor`, `buildOverview` no M17).
- **Ferramenta de DS** (útil para qualquer marca, mas não para o render) vai para o `@pptsx/ds-kit`.

## Como um DS evolui

- **Props de componente seguem semver** do DS: prop nova opcional = minor; prop removida, renomeada ou com padrão diferente = major.
- **O catálogo é a vitrine:** `pptsx-rs init <pasta> --ds <DS>` gera um deck com um slide por caso; compare os PNGs antes e depois de mudar o DS. Mudança visual intencional vai explicada no commit.
- **Regras de lint do DS** têm id com o prefixo do DS (`ds-base/…`); severidade mais alta ou regra nova que acusa decks existentes = minor com nota no CHANGELOG do DS.
- O núcleo tem versão própria: é a do binário.
