# Changelog do pptsx-rs

O motor do pptsx (binário único). As versões anteriores a este arquivo estão nos commits e nas releases do GitHub.

## 1.2.0

O pptsx agora é só o binário em Rust que interpreta o TSX: o motor em TypeScript saiu do projeto. É mais rápido e mais prático de compartilhar entre máquinas, porque é um arquivo só, sem Node nem `npm`. Quem já usava o binário não precisa trocar nada por causa disso.

### Novo
- **`@pptsx/ds`: um design system neutro dentro do binário.** `import { Deck, Cover, Section, Content, Closing, Bullets, Stats, BigNumber, Columns, Steps, Quote, Split, Graph, DataTable } from '@pptsx/ds'` funciona em qualquer pasta, sem `init`, config ou instalação, em `16x9`, `4x3` e `wide`. `brand({ accent, mode: 'light' | 'dark', org, font })` devolve os mesmos componentes com os tokens de uma marca e grava as cores no tema do arquivo. Prop com nome errado ou faltando é `deck-error` com o conserto.
- `<Deck theme={…}>`: o tema do arquivo dito pelo deck (vence o da config). O motor já lia a prop; agora ela está nos tipos e no guia.
- `init --no-ds` e `skill --no-ds`: o deck de exemplo e a skill só com primitivas, como antes.
- `build --pdf`: `<deck>.<tamanho>.pdf` vetorial, uma página por slide visível, do mesmo desenho do PNG (texto em contorno, não selecionável). O MCP `build` aceita `pdf`.
- `build --only 3,5-7`: PNG só desses slides, sem overview; o `.pptx` e os diagnósticos saem inteiros.
- `--param chave=valor` (`ctx.params`) e `--each chave=a,b` (um build por valor, em `<out>/<valor>/`); `ctx.lang`. O MCP `build` e `diagnose` aceitam `params`.
- `readCsv` e `readJson` em `pptsx`: dados ao lado do deck (CSV RFC 4180, `;` do Excel em português, `numbers: true`).
- Gráfico: `lineWidth` (Chart e série), `pointColors` e `labelPoints` (série; `-1` é o último ponto).
- `letterSpacing` próprio no `Span` (medida, XML e prévia).
- Rodapé por slide (`<Slide footer={false | …}>`) e por layout (`defineLayout(…, { footer })`); placeholder opcional com `?` (`'title?'`).
- `editable: true` (config ou `createDs`): liga `lineBreaks: 'auto'` e `embedFonts`. `target: 'projetor' | 'tela' | 'celular'` liga o `text-small` no lint.
- `pptsx-rs limits --ds <DS>`: quantos caracteres cabem em cada prop de texto dos componentes, por tamanho.
- `skill --verify`, `--force`, `--bins <pasta>` (binários de outros sistemas, com lançadores) e `{{ds-dir}}`.
- `width="auto"` (e `height`, `min*`, deslocamentos, valores responsivos) e `maxWidth="none"` valem.

### Diagnósticos
- `contrast-low`: texto e fundo pintado atrás dele abaixo do WCAG AA (warning abaixo de 3:1, info entre 3:1 e 4,5:1).
- `flex={0}` num Text de linha: o estouro e a palavra partida dizem a causa (`data.cause: "flex-basis-0"`).
- `NaN`/`Infinity` nos dados e nos eixos do gráfico são erro com o ponto; `null` é o ponto vazio (sem `<c:pt>`, célula vazia, linha quebrada).
- No lint (info): `font-not-embedded`, `text-small` (com `target`), `slide-sparse`, `chart-cramped`.
- `check --json` e `lint --json` respondem JSON também quando o deck não avalia ou não resolve: um diagnóstico `error` no slide 0 (`deck-error` com `data.file`/`line`/`column`; `structure` ou `legacy-prop` com o `path`). Antes o stdout saía vazio. O MCP `diagnose` e `lint` passam a devolver esse diagnóstico.
- Prop desconhecida com nome parecido com uma que existe (`fontsize`, `font-size`, `colour`, `bg`): o `css-not-emitted` pergunta "Você quis dizer `fontSize`?" e traz `data.suggestion`.
- `<Chart>` com `kind` desconhecido, `data` que não é `{ categories, series }` ou sem uma das duas props é erro com a lista do que existe. Antes saía um placeholder cinza e só um aviso no stderr.

### Corrigido
- **O build não diz mais que deu certo quando um arquivo não foi gravado.** PNG, overview ou `diagnostics.json` que não grava é erro com o caminho e código de saída 1; o resto do build sai do mesmo jeito.
- **O MCP `build` não devolve o relatório de um build anterior.** Quando o deck não avalia ou o relatório não grava, os diagnósticos são os do deck de agora e a lista de arquivos vem vazia.
- O JSON do MCP `build` é válido com acento decomposto no caminho (como o macOS costuma gravar "apresentação").
- O MCP `preview` aceita `params`, como `build` e `diagnose`: antes mostrava sempre o deck sem parâmetros.
- `--watch` observa também os dados que o deck lê (`readCsv`, `readJson`, `node:fs`) e as imagens; com `--each`, os módulos importados; e uma config com erro, para o conserto dela refazer o build.
- `localeCompare` ordena acentos como o português espera ("Água" antes de "Bahia") e aceita `numeric` e `sensitivity`; outra opção é erro em vez de ser ignorada.
- `normalize('NFD')` (e as outras formas) funciona: antes devolvia o texto igual, e o truque de tirar acentos não tirava.
- Regex com grupos com nome: `match.groups`, `$<nome>` no `replace` e o objeto de grupos na função.
- A ajuda do `skill` mostra `--bins`, `--force` e `--verify`; o Rust mínimo para compilar é o 1.97 (o README dizia 1.85), e o `cargo` avisa.

### Desempenho
- O `build` com PNGs leva cerca de metade do tempo (deck de exemplo em dois tamanhos: 178 → 94 ms) com o binário otimizado para velocidade, que passa de 6,7 para 7,7 MB. Os arquivos gerados são idênticos.
- Um deck de 100 slides usa 198 MB para desenhar os PNGs, e não 793 MB: as imagens saem em paralelo até o número de núcleos, e não uma thread por slide.

### Mudou
- `init` e `types` gravam só os 32 arquivos de tipos do `pptsx` que o editor usa: saíram os 133 que descreviam o interior do motor em TypeScript. Num projeto que já existe, os antigos ficam na pasta, sem efeito.
- `localeCompare` com uma opção que o motor não tem (`ignorePunctuation`, `caseFirst`) para o build com a posição; antes era ignorada. O idioma pedido continua sem efeito na ordem: vale a das línguas latinas em geral.
- O `build` sai com 1 quando um arquivo de saída não grava (acima): um script que dependia do 0 vai notar.
- **O `init` sem `--ds` cria um deck com o `@pptsx/ds`** (capa, seção, dois slides de conteúdo e encerramento) em vez do deck de duas telas com primitivas; `--no-ds` traz o antigo. O `tsconfig.json` e o `pptsx.config.ts` são os mesmos.
- **A `skill` sem `--ds` documenta o `@pptsx/ds`**: o `SKILL.md` ganha a seção do design system, sai `references/ds.md` e os `mcp/*.json` passam `--ds @pptsx/ds`.
- `init` e `types` gravam também os fontes do `@pptsx/ds` em `.pptsx/types/@pptsx/ds/`.
- **Um `<Chart>` inválido agora para o build, sem `.pptx`** (`kind` desconhecido, `data` fora do formato, ou sem uma das duas props). Antes o arquivo saía com um placeholder cinza no lugar do gráfico.
- O deck do `pptsx-rs init` sai sem diagnósticos (o rodapé de exemplo tinha contraste de 3,05:1).
- A rosca da prévia é desenhada com setores de anel (sem máscara); a fatia única de 100% agora aparece.
- A linha do gráfico na prévia tem pontas e junções redondas, como o `cap="rnd"` do arquivo, e os rótulos de valor da linha sobem (ou descem) a metade da linha e do marcador, sem encostar neles: muda o PNG de todo gráfico de linha com rótulos (o arquivo não muda).
- `build --each` grava `<deck>-<valores>.*` (antes, sem o valor no nome) e aceita vários `--each` (as combinações; `lang` troca o idioma); `--name` escolhe o nome dos arquivos.
- `readCsv` com `numbers: true`: vírgula decimal no CSV de `;`, célula vazia = `null`; milhar só no padrão de milhar (o ambíguo fica texto). `formatNumber` em `pptsx`.
- `skill --ds <arquivo>` acha a raiz do DS pela pasta com `package.json`, `starter.tsx` ou `skill/`.
