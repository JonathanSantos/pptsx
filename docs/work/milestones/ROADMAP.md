# Roadmap pós-MVP — M6 a M10

> **Histórico.** Os marcos M6–M19 foram feitos sobre o motor antigo, e os caminhos e comandos com `npm` são os da época. O motor em TypeScript saiu do projeto em dezembro de 2026; o atual é o binário em Rust, descrito no [README do crate](../../../packages/pptsx-rs/README.md).

Origem: `docs/work/reports/REVIEW-2026-10-13.md`. Cada marco segue o fluxo de `docs/work/README.md` (refinar → onda paralela → integração → validação → gate). As regras do `CLAUDE.md` continuam valendo: `src/core/*` só pelo orquestrador (tarefa `Mx-0`), um dono por pasta por onda, testes só pelo tester.

| Marco | Tema | Por que primeiro | Paraleliza com |
|---|---|---|---|
| [M6](M6.md) | Diagnósticos que apontam a causa; shrink por busca binária; piso de legibilidade | Maior impacto por esforço: só mexe em `fit/` e corta pela metade as iterações de um agente | M7 |
| [M7](M7.md) | Pacote publicável, `init`, `--watch`, `lineBreaks`, limpezas | Hoje ninguém consegue instalar e usar fora do repo | M6 |
| [M8](M8.md) | Rich text, NBSP/`nowrap`, `align="baseline"`, fontes do sistema e embed | Limitação mais sentida ao escrever slides reais | — (depende de M6 e M7) |
| [M9](M9.md) | Props responsivas por breakpoint; slide de continuação | Tira os ternários do deck e resolve listas longas | — (depende de M8) |
| [M10](M10.md) | `Chart` e `Table` nativos | Fecha a promessa de "tudo editável" | — (depende de M9) |
| [M11](M11.md) | Motor CSS (adoção da PoC): box model, grid, z-index, herança | DX: agentes e devs escrevem CSS; nós −26 % na demo | — (depende de M10) |
| [M12](M12.md) | Formas, conectores e ícones: diagramas nativos | Maior buraco para "interfaces": só 4 formas e nenhum ícone | sequencial (sem onda) |
| [M13](M13.md) | Texto e tipografia: pesos numéricos, sobrescrito, links, continuação de texto, número de slide | Texto é 80 % do slide; cinco buracos práticos | sequencial (sem onda) |
| [M14](M14.md) | Gráficos e tabelas 2: barra horizontal/empilhada, área, doughnut, scatter, combo; merges, estilo por célula, `Table paginate` | Último buraco grande de conteúdo | sequencial |
| [M15](M15.md) | Arquivo e tema: cores e fontes do tema, seções, slide oculto, notas formatadas, propriedades, masters opt-in | Arquivo editável de verdade no PowerPoint | sequencial |
| [M16](M16.md) | Dívidas do motor, visão única do nó, servidor MCP, preview ao vivo, lint/codemod, CI; candidata a 1.0 | Prepara a 1.0 e muda o canal de uso (agentes sem shell) | sequencial |
| [M17](M17.md) | Extração: ganchos para DS no núcleo (`defineComponent`, regras de lint, `renderFragment`, MCP agregador, `defineDs`), workspaces, `@pptsx/ds-kit` e `@pptsx/ds-base`; núcleo sem marca | pptsx vira base para DS nascerem sem hackear | sequencial |
| [M18](M18.md) | Redondo antes de liberar: variantes tipadas, schema automático e `lint` no MCP, catálogo em `.pptx`, scaffolds, CI em matriz e empacotamento, núcleo 1.0 sem aliases, **bundle de arquivo único (build secundário) e skill para Claude e Copilot/VS Code**, guia do kit reescrito, lista do dono | Publicar `pptsx` 1.0.0, `ds-kit` e `ds-base` 0.2.0, com skill e bundle na release | sequencial |
| [M19](M19.md) | Composição: min-width no grid, proporção esticada, ids de conector por componente (feitos); **`Container` — responsivo pelo espaço do componente (proposta, aguarda o dono)** | DS grande mostrou que 2–3 componentes por slide quebram sem saber o próprio espaço | sequencial |

```
M6 ‖ M7  ─▶  M8  ─▶  M9  ─▶  M10  ─▶  M11  ─▶  M12  ─▶  M13  ─▶  M14  ─▶  M15  ─▶  M16  ─▶  M17  ─▶  M18  ─▶  M19
```

## Próximos (anotado em 23/11/2026, para fazer depois)

Vieram das sessões simuladas de 23/11 (`docs/work/reports/CENARIOS-USO-2026-11-23.md` e `DOCS-DS-2026-11-23.md`, locais). Ordem de prioridade:

**Feito em 23/11/2026** (os três e o resto dos pontos de melhoria do dia; ver `docs/work/reports/MELHORIAS-2026-11-23.md`): `contrast-low` em dois degraus (warning abaixo de 3:1), `build --pdf` vetorial (texto em contorno, ainda não selecionável), `--param`/`ctx.params`, `--each` repetível com `lang`, `ctx.lang`. Fica para depois o que as sessões pediram e não entrou (lista no fim do relatório).

| # | Item | Por quê | Esboço |
|---|---|---|---|
| 1 | **Diagnóstico de contraste** | Pedido nº 1 do Opus na validação: texto claro sobre cartão branco passou por `check` e `lint` sem aviso; só o PNG mostrou | `contrast-low` (warning) quando o texto e o fundo pintado atrás dele ficam abaixo de WCAG AA (o `@pptsx/ds-kit` já tem `contrastOf`, `AA_TEXT`, `AA_LARGE`) |
| 2 | **PDF nativo** | Pedido em 3 de 8 cenários (diretoria no iPad, e-mail); hoje os agentes montam PDF só de imagem com PIL | `build --pdf` ao lado do `.pptx`, do mesmo SVG do preview (vetorial); texto selecionável pede emitir texto com a fonte embutida, não contornos |
| 3 | **Parâmetros no deck e vários decks de um só** | Deck por região/cliente saiu por um arquivo-sinal lido pelo deck | `build deck.tsx --param regiao=Sul` → `ctx.params.regiao`; `build --each regiao=Sul,Norte,…` com uma pasta por valor |

## Exploração proposta

| Item | Onde | Estado |
|---|---|---|
| PoC: motor de layout "como um browser" em memória (box model, display, flex completo, grid, z-index, herança) com de/para para PPTX | [`../poc/browser-layout.md`](../poc/browser-layout.md) | aprovada (14/10) → [M11](M11.md) |

## Pendências do dono (não bloqueiam os marcos, mas valem antes de publicar)

| Item | Onde | Marco que depende |
|---|---|---|
| Validar calibração no PowerPoint e Google Slides (`dist/calib/final2/calibration.16x9.pptx`) | relatório `docs/work/reports/M3-calibration.md` | M8-F repete a calibração com rich text |
| Decidir o nome do pacote (`pptsx` confunde com o runner `tsx`) | `package.json`, `jsxImportSource`, docs | M7-0 |
| ~~Fontes embutidas~~ → PowerPoint usa EOT (spike M8-S, teste do dono); opção `embedFonts` desligada por padrão | — | ✅ |

## Critérios de sucesso do roadmap

- [x] Um deck fora do repo, num projeto com `npm install pptsx`, gera .pptx com `npx pptsx build`. → M7-G: tarball instalado do zero, `init` + `build` exit 0, PNGs idênticos aos do repo.
- [x] O `broken.tsx` original do LOG (restaurado em M6-E) é corrigido por um agente virgem em **≤ 3 builds** (hoje: 7). → M6-H: exit 0 sem warning no 2º build.
- [x] `demo.tsx` reescrito com props responsivas não tem nenhum ternário sobre `ctx` fora de `defineDeck`. → M9-D/E: nenhum `ctx.` na demo; 15 PNGs byte a byte iguais aos de antes.
- [x] Um slide com 12 bullets longos vira dois slides automaticamente, sem diagnóstico `error`. → M9-E: `long-list.tsx` vira 2 slides em 4x3 (6/6) e 3 em 16x9 (4/4/4), só `slide-continued` (info).
- [x] O gráfico da demo é um gráfico nativo editável no PowerPoint. → M10-H: nativo e editável no Keynote (`count of charts` = 1); PowerPoint pelo dono.
- [ ] `npm test` continua verde em cada gate; nenhum marco reduz a cobertura dos contratos.
- [x] **M18:** pacotes prontos para publicar — `pptsx` 1.0.0 sem aliases (`lint --from 0.x` migra; `legacy/` com as mesmas fixtures), `@pptsx/ds-kit` e `@pptsx/ds-base` 0.2.0; um nome CSS errado numa variante não compila e o `KpiCard` não tem `as`; `createDs` sem schema responde no MCP; catálogo em .pptx conferido no Keynote; `pptsx-ds init` + `pptsx init --ds` + build + catálogo provados fora do repo com tarballs; `publish-check` dos três limpo; bundle `pptsx.mjs` com XML idêntico ao build normal em 27 decks, sem node_modules; skill gerada (Claude e Copilot) com agente virgem no Claude Code em 1 build; agentes virgens de DS (só o README novo) e de deck pelo MCP, ambos em 1 build. **Do dono** (docs/work/VALIDACAO-DONO.md): PowerPoint e Google Slides, CI em matriz no GitHub, Copilot, `repository`/`private` e a tag.
- [x] **M17:** monorepo com `pptsx` (núcleo sem marca: nenhum componente além das primitivas, nada de tokens/tema/layout de marca), `@pptsx/ds-kit` e `@pptsx/ds-base`; o `ds-base` reconstrói a demo, a galeria e os decks de texto/dados/arquitetura/arquivo só com a API pública, com os mesmos frames (±1 pt) e o XML da demo idêntico; um DS de terceiro (Aurora: 3 componentes, tema, 2 regras) criado do zero pelo agente virgem só com o guia do `ds-kit`, em 2 builds, conferido no Keynote; as regras do DS aparecem no `pptsx lint` e o guia dele no MCP sem o núcleo citar o DS.
- [x] **M16:** BOARD sem backlog aberto de M6–M15 (cada linha restante com decisão); agente só com o `pptsx-mcp` corrigiu o `broken.tsx` com 1 `build`; `preview --serve` atualiza em < 1 s depois de salvar (teste de ponta a ponta com o bin e `fs.watch`) e destaca o nó pelo path; `lint --fix` migra o `broken-original.tsx` com os mesmos paths e frames ±1 pt; CI escrito (sem remoto configurado, ainda não rodou no GitHub). Candidata a 1.0 depois da validação do dono no PowerPoint.
- [x] **M15:** demo com o tema dos tokens idêntica no Keynote e repintada ao trocar só `accent1`; `arquivo.tsx` com masters Capa/Conteúdo importados pelo Keynote (faixa e assinatura no master, título ligado ao placeholder), slide oculto pulado, notas em dois parágrafos; demo sem layouts com XML idêntico ao de antes; agente virgem com tema, seções, oculto e notas em 1 build, 0 diagnóstico. PowerPoint (seletor de cores, seções, Redefinir/Novo slide, notas formatadas) pelo dono.
- [x] **M14:** `graficos.tsx` (12 kinds, 10 gráficos nativos no Keynote, combo com eixo secundário) e `tabelas.tsx` (cabeçalho duplo mesclado, rowSpan, cor por valor com `cell()`, ícones e rich text, 40 linhas paginadas com cabeçalho repetido) sem error/warning e iguais ao preview no Keynote; agente virgem com dashboard empilhado + tabela por valor em 2 builds, 0 diagnóstico. PowerPoint (combo com eixo secundário, merges, formatos de eixo) pelo dono.
- [x] **M13:** `relatorio.tsx` (3 slides → 6 por continuação, notas em sobrescrito com link, Inter 300/600, "n / 6" em todos) sem error/warning e com as mesmas linhas no Keynote; calibração 34/34 e rica 43/43 (30 + 13 novas); pesos certos com a Inter instalada; agente virgem com relatório de 2 páginas no 1º build. PowerPoint (links, numeração, pesos embutidos) pelo dono.
- [x] **M12:** fluxo.tsx e arquitetura.tsx sem diagnóstico, Keynote ±1 pt nos nós (16:9 e 4:3), tudo nativo (ícone raster só com aviso); agente virgem com fluxograma de 5 nós em 1 build. PowerPoint pelo dono.
- [x] **M11:** `src/` é o motor CSS; `poc/` removido; demo antiga (aliases) ±1 pt das fixtures; calibração 34/34 e 30/30 no Keynote; agente virgem com grid + margin + wrap em 3 builds (1º já sem erro). → gate M11.
