# Guia do agente — pptsx

Este é o único documento de que você precisa para (1) escrever slides novos e (2) corrigir erros lendo `diagnostics.json` e o overview PNG. É o guia do **binário** `pptsx-rs`: nada aqui pede Node, `npm` ou instalação. Onde aparece `pptsx-rs`, use o caminho do binário que você tem (numa skill, `<pasta-desta-skill>/bin/pptsx-rs`).

## 1. Modelo mental

1. Você descreve **estrutura**, não posição: não existem coordenadas x/y. O layout é **CSS escrito como props** (camelCase): box model, flexbox, grid, `position`, `zIndex`. Se você sabe CSS, já sabe 90% da API.
2. Uma diferença intencional em relação ao browser: **`Box` sem `display` é uma coluna flex que estica os filhos** (o que um slide quer quase sempre). `display="flex"` explícito é **row**, como no CSS. O `Slide` também é coluna flex.
3. A engine **mede o texto** com a fonte real, quebra as linhas e, se não couber, **reduz a fonte** (até um mínimo), corta com reticências ou reporta erro.
4. O mesmo arquivo gera vários tamanhos (16:9, 4:3…). Props que mudam por tamanho recebem um **valor responsivo** (`{ base: 20, wide: 24 }`), sem `if`/ternário sobre `ctx` (§2 "Breakpoints").
5. Todo problema vira um **diagnóstico** com `path` até o nó e uma `message` que diz o que fazer. Exit code 0 = sem `error`. O que não existe no PPTX (`overflow: hidden`, `filter`…) vira o warning `css-not-emitted`: nada some em silêncio.

## 2. Esqueleto de um deck

Um deck é um arquivo `.tsx` numa pasta sua (`pptsx-rs init <pasta>` cria a pasta pronta: ver §7). As primitivas vêm de `pptsx`. **Para um deck comum, comece pelo `@pptsx/ds`**, o design system que vem no binário (capa, seção, conteúdo, números, lista, gráfico, tabela: §5); se o projeto tem um design system próprio, os componentes vêm do módulo dele:

```tsx
import { Box, Deck, Slide, Text, defineDeck } from 'pptsx';

// Cores e tamanhos num lugar só. Com um design system, isto vem dos tokens dele.
const cor = { tinta: '#1B2A4A', apoio: '#5B6680', fundo: '#F4F6FA', branco: '#FFFFFF', destaque: '#2F6FED' };

export default defineDeck((ctx) => (
  <Deck>
    <Slide padding={48} justifyContent="flex-end" gap={12} backgroundColor={cor.tinta} color={cor.branco}>
      <Text fontSize={40} fontWeight="bold">Resultados do trimestre</Text>
      <Text fontSize={18} color="#C9D3E8">Diretoria · outubro</Text>
    </Slide>
    {/* fontFamily e color descem do Slide para todos os Text (herança) */}
    <Slide padding={40} gap={16} backgroundColor={cor.fundo} color={cor.tinta}>
      <Text fontSize={28} fontWeight="bold">Destaques</Text>
      <Box flex={1} backgroundColor={cor.branco} borderRadius={8} padding={16} gap={8} fontSize={18}>
        <Text>Receita cresceu 18%</Text>
        <Text>Churn caiu para 2,1%</Text>
        <Text color={cor.apoio}>Gerado em {ctx.name}.</Text>
      </Box>
      <Text fontSize={11} color={cor.apoio} marginTop="auto">Rodapé no fim do slide</Text>
    </Slide>
  </Deck>
));
```

Regras: `export default defineDeck((ctx) => <Deck>…</Deck>)`; filhos do `Deck` são só `Slide` (direto ou via layout que devolve `Slide`). Componentes são funções puras `(props) => elemento` (sem hooks, sem estado). `.map` em listas não precisa de `key`.

**Herança:** `fontFamily`, `fontSize`, `fontWeight`, `fontStyle`, `color`, `lineHeight`, `textAlign`, `letterSpacing` e `textTransform` declarados num `Slide`/`Box` descem para todos os `Text` de dentro (o mais próximo vence). Defina a cor e a fonte uma vez no Slide ou no cartão e escreva nos `Text` só o que muda. `Table` herda família, tamanho, cor e `lineHeight`; `Chart`, família e cor.

`ctx` (um por tamanho renderizado; todos os números em pt, 1 pol = 72 pt):

| campo | 16x9 | 16x10 | 4x3 | wide |
|---|---|---|---|---|
| `ctx.name` | `'16x9'` | `'16x10'` | `'4x3'` | `'wide'` |
| `ctx.width × ctx.height` | 720 × 405 | 720 × 450 | 720 × 540 | 960 × 540 |
| `ctx.aspect` (w/h) | 1.78 | 1.6 | 1.33 | 1.78 |
| `ctx.scale` = min(w/720, h/405) | 1 | 1 | 1 | 1.33 |

Note: 16:9 e 4:3 têm a **mesma largura**; o 4:3 é **mais alto**. Por isso em 4:3 vale empilhar (breakpoint `tall`) e usar a altura extra. Tamanho custom: `--size 10x7.5in` (nome `custom-10x7.5`).

### Breakpoints (props responsivas)

Toda prop de `Slide`, `Box`, `Text`, `Image`, `Shape`, `Chart` e `Table` aceita um valor fixo **ou** um objeto por breakpoint com `base` obrigatória, inclusive dentro de `style`:

```tsx
<Text fontSize={{ base: 24, tall: 28, wide: 30 }}>…</Text>
<Box display="grid" gridTemplateColumns={{ base: 'repeat(3, 1fr)', tall: 'repeat(2, 1fr)' }} gap={{ base: 16, tall: 24 }}>…</Box>
<Text display={{ base: 'none', tall: 'flex' }}>Só aparece em 4:3</Text>
```

| chave | ativa quando | 16x9 | 16x10 | 4x3 | wide |
|---|---|---|---|---|---|
| `tall` | `ctx.aspect < 1.5` (mais "quadrado": muda a **estrutura**) | | | ✓ | |
| `wide` | `ctx.scale > 1.2` (maior nos dois eixos: muda a **tipografia**) | | | | ✓ |
| nome exato (`'16x9'`, `'4x3'`, `'custom-10x7.5'`) | `ctx.name` igual | ✓ | ✓ | ✓ | ✓ |

- **Precedência:** nome exato > `wide` > `tall` > `base`. Vale a primeira chave ativa presente no objeto; nenhuma → `base`. Um custom grande e quadrado (`13.33x10in`) é `wide` e `tall`: `wide` vence.
- **`base` é obrigatória**: `{ tall: 24 }` não compila e, vindo de JS, é erro de estrutura `Prop "fontSize" de <Text>: objeto responsivo sem a chave "base"`. Chave errada (`{ base: 20, tal: 24 }`) → `breakpoint desconhecido: "tal"`.
- Não há como "desligar" uma prop num breakpoint (`{ base: '100%', tall: undefined }` resolve para `'100%'` no `tall`): mude o valor (`maxWidth={{ base: '80%', tall: '100%' }}`), não a presença. Para **esconder um nó**, use `display={{ base: 'flex', tall: 'none' }}`.
- **Não são responsivos:** `src`, `kind`, `notes`, `children`, e o estilo de `Span`/`B`/`I`. `data` (Chart), `columns` e `rows` (Table) são objetos/arrays sem `base`: valem como valor comum, e também aceitam `{ base: …, tall: … }`. `margin: { top: 10 }` e `background: { image }` (sem `base`) continuam valores comuns.
- **`ctx.pick(valor)`** resolve com a mesma regra no seu código, para o que não é prop de primitiva: quantos itens mostrar, texto alternativo. `items.slice(0, ctx.pick({ base: 4, tall: 6 }))`, `title={ctx.pick({ base: 'Receita', wide: 'Receita recorrente mensal' })}`.
- Componentes repassam o valor responsivo **sem resolver** (`<Text fontSize={size}>`); a engine resolve ao chegar na primitiva (§5).

### Arquivo para editar: tema, propriedades, seções, oculto, notas

Para quem vai abrir o `.pptx` e editar no PowerPoint/Keynote. Nada disso muda o layout nem o PNG. O tema também pode vir do próprio deck, `<Deck theme={…}>` (vence o da config): é assim que um design system leva as cores da marca para o arquivo sem pedir config.

```ts
// pptsx.config.ts (na pasta de onde você roda o build)
import { defineConfig } from 'pptsx';
export default defineConfig({
  theme: {
    name: 'Marca',
    colors: { dark1: '#1B2A4A', light1: '#FFFFFF', dark2: '#5B6680', light2: '#F4F6FA', accent1: '#2F6FED', accent2: '#1E9E6A', accent3: '#D64545' },
    fonts: { heading: 'Arial', body: 'Arial' },
  },
  document: { author: 'Ana Souza', company: 'ACME', subject: 'Resultados do 3º tri', keywords: ['resultados', 'q3'] },
});
```

- **De onde vem a paleta:** escreva o objeto `theme` à mão, com os mesmos hex que o deck usa, ou importe o do design system (`import { ds } from './ds/src/index.ts'` e `theme: ds.theme`; um DS monta o tema dos tokens com `themeOf(tokens, mapa)` do `@pptsx/ds-kit`, §5). Imports na config são relativos ao arquivo da config.
- **Tema:** 12 cores possíveis (`dark1`, `light1`, `dark2`, `light2`, `accent1`…`accent6`, `hyperlink`, `followedHyperlink`); as que você não der ficam com as do Office. Toda cor do deck **igual** (mesmo hex) a uma cor declarada sai como cor do tema: no seletor de cores aparece a paleta e trocar `accent1` repinta tudo que usa `accent1` (formas, textos, gráficos). Cor diferente (mesmo que parecida) continua fixa. Dois slots com o mesmo hex: vale o acento (accent1…6 antes de dark/light); não declare o mesmo hex duas vezes. No XML, `dark1`/`light1`/`dark2`/`light2` aparecem como `tx1`/`bg1`/`tx2`/`bg2` (é o mesmo slot). `fonts.heading`/`fonts.body`: textos nessas famílias saem como fontes do tema (a medição não muda; a família precisa estar registrada em `fonts` como qualquer outra, Arial já está).
- **Propriedades:** sem `document.title`, a CLI usa o nome do arquivo do deck (`deck.tsx` → "deck"): dê `title` quando o nome do arquivo não serve.
- **Seções** (painel de slides do PowerPoint): `<Deck sections={[{ title: 'Abertura', from: 1 }, { title: 'Resultados', from: 3 }]}>`. `from` é o número do `<Slide>` no seu Deck (base 1), crescente, títulos únicos; a paginação é traduzida. Slides antes da 1ª seção vão numa "Seção padrão". O overview mostra o nome da seção sob o 1º slide dela.
- **Slide oculto:** `<Slide hidden>` (um componente de layout precisa repassar a prop ao `Slide` dele) continua no arquivo e é pulado na apresentação; no overview sai esmaecido com "oculto". Bom para slides de reserva.
- **Notas formatadas:** `notes={<>Abra com <B>a meta</B>.{'\n'}Depois, <I>o gráfico</I>. Fonte: <Span href="https://…">relatório</Span>.</>}`. `\n` = parágrafo; negrito, itálico, cor, sublinhado e link externo saem nas notas (`slide:N` em nota vira só texto).

## 3. Primitivas e props CSS

Unidades: número = **pt**; `'12px'` e `'12pt'` = 12 pt; `'50%'` = percentual do pai (tamanhos, `inset`, `margin`, `padding`). Shorthands como no CSS: `padding="8 16"`, `margin="0 auto"`, `border="2px solid #CCD3E0"`, `flex={1}`, `inset={0}`. Cores: `'#RRGGBB'`, `'#RGB'`, `rgba(27,42,74,0.2)` ou nome (`'white'`). `box-sizing` é sempre border-box: `width` inclui padding e borda.

**A regra que mais importa:** `Box` sem `display` = coluna flex que estica os filhos na largura. `display="flex"` = row (CSS). `display="grid"` = grid. `Slide` = coluna flex.

| tema | props | notas |
|---|---|---|
| Display | `display="flex" \| "block" \| "grid" \| "none"` | `block` = coluna com colapso de margens verticais entre irmãos; `none` não emite o nó (os irmãos mantêm o índice no path) |
| Caixa | `width`, `height`, `minWidth`, `maxWidth`, `minHeight`, `maxHeight` (número, `"50%"`, `"auto"`, o padrão; `"none"` no max-*), `aspectRatio`, `margin` (`marginTop="auto"` empurra), `padding`, `border`, `borderTop/Right/Bottom/Left`, `borderWidth/Color/Style` (`solid`/`dashed`/`dotted`), `borderRadius` (número) | vale em `Box`, `Text`, `Image`, `Table`: uma "pílula" é um `<Text padding backgroundColor borderRadius>`. Borda ocupa espaço (como no CSS). `borderRadius` só sai com borda **igual** nos quatro lados (ou sem borda): com `borderTop`/`borderLeft` isolado o fundo arredonda mas a linha sai reta → `css-not-emitted`. Cartão com faixa colorida: `borderTop` **sem** `borderRadius`, ou `borderRadius` + `boxShadow` sem borda por lado |
| Flex | `flexDirection`, `flexWrap="wrap"`, `gap` / `rowGap` / `columnGap`, `justifyContent`, `alignItems`, `alignContent`, `alignSelf`, `flex={1}`, `flexGrow`, `flexShrink`, `flexBasis`, `order` | valores CSS: `'flex-start'`, `'center'`, `'flex-end'`, `'space-between'`, `'space-around'`, `'space-evenly'`, `'stretch'`, `'baseline'` (`'start'`/`'end'` também valem) |
| Grid | `gridTemplateColumns/Rows` (pt, `%`, `fr`, `auto`, `min-content`, `max-content`, `minmax(a, b)`, `repeat(n, …)`), `gridAutoRows/Columns`, `gap`; no item: `gridColumn="1 / 3"`, `"span 2"`, `"2 / -1"`, `gridRow`, `justifySelf`, `alignSelf`, `placeItems/placeSelf` | auto-placement por linhas; itens esticam na célula por padrão |
| Posição | `position="relative" \| "absolute"`, `top/right/bottom/left/inset`, `zIndex` | absoluto mede pela borda do pai e sai do fluxo (só para **decoração**: não gera diagnóstico de caixa). Ordem de pintura abaixo |
| Texto (herda) | `fontFamily`, `fontSize`, `fontWeight` (`'bold'`, `600`, 1–1000: a face registrada mais próxima), `fontStyle="italic"`, `color`, `lineHeight`, `textAlign`, `letterSpacing`, `textTransform` | §4. Em `Slide`/`Box` só descem para os filhos |
| Pintura | `backgroundColor`, `backgroundImage="url(./foto.png)"` (cover), `boxShadow="0 4px 12px rgba(0,0,0,.2)"` (uma, externa), `opacity`, `rotate={12}` ou `transform="rotate(12deg) translate(4px, 0)"`, `zIndex` | opacidade e rotação valem para o nó e os filhos |
| Escape | `style={{ … }}` | qualquer CSS em camelCase; vence as props. O que não tem de/para vira `css-not-emitted` |

### Por primitiva

| primitiva | props próprias (além das CSS acima) | filhos |
|---|---|---|
| `Deck` | `footer?` (conteúdo repetido em todo slide, inclusive nas partes paginadas; ver §4 "Número de slide e rodapé"), `sections?: { title, from }[]` (seções do arquivo; ver "Arquivo para editar") | só `Slide` |
| `Slide` | `backgroundColor`, `backgroundImage="url(…)"`, `notes?` (texto ou rich text: `<>Fale da <B>meta</B>.</>`), `hidden?` (slide oculto) | primitivas/componentes |
| `Box` | `paginate?: boolean` (ver "Paginação"), `shape?` (geometria do fundo/borda, ver "Diagramas"), `href?` (link na caixa inteira), `placeholder?` (§5 "Layout do arquivo") | primitivas/componentes |
| `Container` | as de `Box`, menos `paginate` e `placeholder`; o tamanho vem do pai e das props (ver "Container") | **uma função** `(box) => elemento`, chamada com o espaço medido |
| `Text` | `fit`, `minSize`, `maxLines`, `nowrap`/`whiteSpace="nowrap"`, `href`, `paginate` (§4), `placeholder?` (§5) | strings/números e `Span`/`B`/`I`/`Sup`/`Sub` |
| `Span` | `fontWeight`, `fontStyle`, `color`, `textDecoration`, `fontSize`, `fontFamily`, `letterSpacing` (o próprio; sem ele, herda o do Text), `verticalAlign` (`'super' \| 'sub'`), `href` (**sem** `lineHeight`: é do Text) | strings/números e outros `Span`/`B`/`I`/`Sup`/`Sub`; **só dentro de `Text`** |
| `B` / `I` / `Sup` / `Sub` | atalhos de `Span fontWeight="bold"` / `fontStyle="italic"` / `verticalAlign="super"` / `verticalAlign="sub"` | como `Span` |
| `SlideNumber` | `format?: 'n' \| 'n / total'` (padrão `'n'`), mais as props de texto (`fontSize`, `color`, `fontWeight`…) | nenhum |
| `Image` | `src: string` (obrigatório; relativo ao arquivo do deck; PNG ou JPEG, SVG vai em `Icon`), `objectFit?: 'contain' \| 'cover'` (padrão `'contain'`), `href?`, `placeholder?` (§5) | nenhum |
| `Shape` | `kind` (obrigatório; 24 formas, ver "Diagramas"), `backgroundColor` (cor da forma), `stroke`/`strokeWidth` (linha da forma; `line` e `bracketPair` sem `stroke` saem pretas), `radius` (roundRect), `flipH`/`flipV`, `lineStyle` (`'solid' \| 'dashed' \| 'dotted'`), `lineCap` (`'flat' \| 'round'`), `startArrow`/`endArrow` (**só em `line`**: `'arrow' \| 'triangle' \| 'stealth' \| 'diamond' \| 'oval'`) | nenhum |
| `Path` | `d` (obrigatório; `M L H V C S Q T A Z` do SVG), `viewBox?: [w, h]`, `[x, y, w, h]` ou a string do SVG `"x y w h"` (padrão: a caixa do `d`), `fill`, `stroke`, `strokeWidth` (pt), `lineCap`, `lineJoin` (`'miter' \| 'round' \| 'bevel'`), `lineStyle` | nenhum |
| `Icon` | `src` (obrigatório; `.svg`), `size?` (altura em pt, padrão 24), `color?` (padrão: a cor de texto herdada), `recolor?` (padrão `true`: preto também vira `color`), `render?: 'auto' \| 'shape' \| 'image'` | nenhum |
| `Connector` | `from`, `to` (ids, obrigatórios), `fromSide`/`toSide` (`'top' \| 'right' \| 'bottom' \| 'left' \| 'auto'`), `route` (`'straight' \| 'elbow'`), `startArrow`/`endArrow` (padrão: só `triangle` no fim), `stroke`, `strokeWidth` (1,5), `lineStyle`, `label`, `labelStyle={{ fontSize, color, background, font }}` (padrões: 12 pt, `#333333`, sem fundo, a fonte herdada do pai) | nenhum (só props; **não aceita CSS**) |
| `Chart` | `kind` (12, ver "Gráficos") e `data: { categories: string[], series: { name, values: (number \| null)[], color?, as?, axis?, lineWidth?, pointColors?, labelPoints? }[] }` (obrigatórios; `null` é o ponto vazio: a linha quebra, sem barra nem fatia; `NaN` é erro; scatter: `series: { name, points: [x, y][] }[]`, sem `categories`), `colors?` (por série; na pizza/rosca por fatia), `legend?: boolean \| { position: 'bottom' \| 'top' \| 'left' \| 'right' }` (padrão: só com 2+ séries; pizza/rosca sempre), `labels?: boolean \| { format?, position?: 'outside' \| 'inside' \| 'center' }` (na linha: `outside` = acima do ponto, `inside` = abaixo, `center` = sobre ele; `format` é o código do Excel em inglês, `'#,##0.0'`, e o `lang` do deck troca os separadores) `xAxis?`/`yAxis?`/`y2Axis?: { title?, min?, max?, step?, format?, grid?, hidden? }`, `holeSize?` (rosca, 10–90, padrão 50), `smooth?`, `markers?` (linha), `lineWidth?` (pt, todas as linhas; padrão 2), `title?`, `size?` (12, tamanho dos rótulos) | nenhum |
| `Table` | `columns: { header, width?, align?, valign? }[]` e `rows` (obrigatórios; célula = `string \| number \| { text?, children?, colSpan?, rowSpan?, fill?, color?, fontWeight?, fontStyle?, align?, valign?, icon? }`, ver "Tabelas"), `headerRows?` (linhas de cabeçalho acima da de `columns`), `cell?: (ctx) => estilo` (estilo por célula calculado), `header?: { fill?, color?, weight? } \| false` (padrão: negrito sem fundo), `stripe?` (fundo da 2ª, 4ª… linha de dados), `border?` (**cor da grade**, 0,5 pt; sem = sem grade), `cellPadding?` (4 pt), `valign?` (padrão `'top'`), `paginate?`, `repeatHeader?` (padrão `true`), `minSize?`, `fit?: 'shrink' \| 'error'`; texto por `fontSize` (14), `fontFamily`, `color`, `lineHeight` | nenhum |

- `Box` sem fundo nem borda é invisível (só agrupa). Com `backgroundColor`/`border` vira retângulo (arredondado com `borderRadius`).
- Para barra, divisória ou marcador, prefira **borda** a um nó: título com barra = `<Text borderLeft="6px solid #2F6FED" paddingLeft={14}>`; divisória = `borderBottom` no bloco de cima. `Shape` fica para elipses, linhas diagonais e formas soltas. `Shape` sem tamanho tem 0 no eixo principal e estica no cruzado.
- `Image` com só `width` (ou só `height`) mantém a proporção. Com `flex={1}` e sem tamanho, ocupa a área toda e `objectFit` decide (`contain` mostra tudo, `cover` preenche e recorta). Sem tamanho nem flex: tamanho natural (px × 0.75 pt).
- `Chart` é **nativo** (editável no PowerPoint/Keynote) e **não tem tamanho próprio**: dê `flex={1}`, `width`/`height`, ou ponha numa célula de grid (estica nela); senão é erro de estrutura. `values` são números (`38.2`); o PowerPoint formata com a vírgula do idioma. `pie`/`doughnut` aceitam **uma** série.
- `Table` é **nativa** e medida pela engine: a largura vem do layout (numa coluna, a largura toda), a altura é a soma das linhas (cada linha = célula mais alta + 2 × `cellPadding`, arredondada a 0,5 pt). Colunas com `width` em pt ficam fixas, em `'%'` são fração da tabela; **sem `width` seguem o conteúdo** (como `table-layout: auto`). `align`/`valign` da coluna valem para todas as células dela (a célula pode trocar). Encolhe como **uma unidade** junto com os `Text` do slide; não há `truncate`: ou encolhe, ou pagina (`paginate`), ou é `table-overflow`.

### Gráficos (`Chart kind`)

| kind | quando usar | dados |
|---|---|---|
| `bar` | comparar categorias (poucas, rótulos curtos) | `categories` + séries |
| `barH` | ranking ou rótulos longos (a 1ª categoria fica **no topo**, na ordem dos dados: para um ranking, ordene do maior para o menor) | idem |
| `stackedBar` / `stackedBarH` | composição de um total por categoria | idem, 2+ séries |
| `stackedBar100` | participação (%) por categoria; o PPTX normaliza cada categoria, os valores **não** precisam somar 100; eixo sai em % | idem |
| `line` | tendência no tempo (`smooth`, `markers`) | idem |
| `area` / `stackedArea` | volume no tempo (sobreposto / somado) | idem |
| `pie` / `doughnut` | partes de um todo, ≤ 6 fatias (`holeSize` na rosca) | **uma** série |
| `scatter` | relação entre duas medidas | `series: [{ name, points: [[x, y], …] }]`, sem `categories` |
| `combo` | duas grandezas na mesma categoria (receita em barra + margem em linha) | cada série com `as: 'bar' \| 'line'` e `axis: 'secondary'` para o eixo da direita |

- **Eixos:** `xAxis` é o de categorias (no scatter, o X numérico); `yAxis` o de valores; `y2Axis` o secundário do combo. `format` é código do Excel (`'0%'`, `'#,##0'`, `'0.0'`); valores em fração (`0.18`) com `format: '0%'` saem "18%". `hidden: true` some com o eixo; `grid: false` tira as linhas de grade.
- **Rótulos:** `labels` mostra os valores; `position` vale por família (barra: fora/dentro/centro; empilhada: centro; área/rosca ignoram).
- **Cor por série:** `series[i].color` vence `colors[i]`. **Cor do texto** (rótulos, eixos, legenda, título) é o `color` do Chart, herdado do pai: rótulo `center`/`inside` numa série escura some — dê `color` claro ao Chart, rótulos `outside` ou séries claras.
- **Rótulos:** `labels` = `true` ou `{ format?, position?: 'outside' | 'inside' | 'center', color? }`. Rótulo dentro da barra ou fatia (empilhados, rosca, `inside`/`center`) troca sozinho para branco ou preto quando a cor do texto não se lê sobre a série; `labels={{ color }}` fixa uma cor. `format` e `xAxis/yAxis.format` são códigos do Excel, e o PNG mostra igual ao arquivo para `0`, `0.0`, `0%`, `#,##0` e literais entre aspas (`0"%"`, `"R$ "0.0`), com vírgula ou ponto conforme o `lang`. `0%` multiplica por 100 (frações 0–1); `0"%"` só acrescenta o símbolo.
- PowerPoint/Keynote redesenham o gráfico: as marcas automáticas dos eixos podem diferir do preview. Fixe `min`/`max`/`step` se importam.

### Tabelas (células, merges, `cell()`, paginate)

- **Célula como objeto:** `{ text: 'Sul', fill: '#EEF2FF', fontWeight: 'bold' }`; rich text com `children: <><B>Normal</B>, sem incidentes</>` (`B`/`I`/`Span`/`Sup`/`Sub`; `children` vence `text`); `icon: { src: 'x.svg', color?, size? }` no início da célula (a célula com ícone fica numa linha só).
- **Merges:** `colSpan`/`rowSpan` como no HTML: a célula ocupa as seguintes, e as linhas de baixo **omitem** as células cobertas (`['Grãos' rowSpan 3, 'Soja', …], ['Milho', …]`). Merge que sai da tabela, se sobrepõe ou deixa a linha com células de mais/de menos é erro de estrutura com a linha citada.
- **`align` da coluna vale também para o título dela** (cabeçalho à direita numa coluna numérica); para trocar só o título, use `headerRows` ou `cell()` com `header`.
- **Altura:** a tabela tem a altura das linhas, não estica com `flex`; num slide com tabela curta, aumente `fontSize`/`cellPadding` (por breakpoint) em vez de deixar o vazio.
- **Cabeçalho de dois níveis:** `headerRows={[[{ text: 'Região', rowSpan: 2 }, { text: '2025', colSpan: 2 }, { text: '2026', colSpan: 2 }]]}` em cima e `columns` com os subtítulos; a coluna coberta pelo `rowSpan` fica com `header: ''`.
- **Estilo calculado:** `cell={({ row, col, value, header }) => …}` devolve `{ fill?, color?, fontWeight?, text?, … }` ou `undefined`. `row` é o índice da linha de **dados** (0 = 1ª). Precedência: cabeçalho/zebra → `cell()` → o que a célula declara. Valor numérico na célula + `cell()` que devolve `text` formatado = cor e formatação pelo número.
- **`paginate`:** linhas de dados que não cabem continuam em clones do slide, com o cabeçalho repetido (`repeatHeader={false}` só na 1ª parte). O corte nunca cai dentro de um `rowSpan` (o grupo vai inteiro para a parte seguinte). A tabela não encolhe enquanto pagina; dê área com `flex={1}` numa coluna. Um nó paginate por slide (Box, Text **ou** Table); não em `position="absolute"`.

### Diagramas: formas, `Path`, `Icon` e `Connector`

Tudo sai **nativo e editável** no PowerPoint/Keynote: cada forma, traço de ícone e seta é um objeto.

**`id`** (qualquer nó): nome para um `Connector` apontar. Único no slide (repetido = erro de estrutura).

**Formas** (`<Shape kind>` solta, ou `<Box shape>` para a caixa ter essa geometria com filhos dentro):

| kind | desenho | kind | desenho | kind | desenho |
|---|---|---|---|---|---|
| `rect` | ▭ | `pentagon` | ⬠ regular | `arrowDown` | ⇩ |
| `roundRect` | ▢ (raio = `borderRadius`) | `hexagon` | ⬡ deitado | `doubleArrow` | ⇔ |
| `ellipse` | ◯ | `octagon` | ⯃ | `pill` | ⬭ (raio = metade da altura) |
| `triangle` | △ | `chevron` | 〉 seta de processo | `star` | ☆ 5 pontas |
| `rightTriangle` | ◺ (ângulo reto embaixo à esquerda) | `arrowRight` | ⇨ (haste 50 % da altura) | `cloud` | ☁ |
| `diamond` | ◇ decisão | `arrowLeft` | ⇦ | `callout` | 💬 retângulo com ponta **abaixo** do frame |
| `parallelogram` | ▱ entrada/saída | `arrowUp` | ⇧ | `bracketPair` | ( ) só traço |
| `trapezoid` | ⏢ (topo mais estreito) | `line` | ╲ quina a quina | `cylinder` | ⛁ banco de dados |

- **`<Box shape="roundRect">`** sem `borderRadius` usa o arredondamento padrão do PowerPoint (~17 % do menor lado); com `borderRadius`, o raio dado. Num `pill`, losango etc. o `borderRadius` é ignorado com `css-not-emitted`.
- **`<Box shape="diamond">`** desenha fundo, borda (uniforme) e sombra com a geometria; os filhos ficam no **retângulo** do padding, como em qualquer Box. Losango e hexágono têm cantos vazios: dê `padding` lateral (`'0 22'`) para o texto não encostar nas pontas. `borderRadius` só vale em `rect`/`roundRect`; borda por lado numa forma → `css-not-emitted`.
- **`<Shape kind="line">`** vai da quina superior esquerda à inferior direita do frame (`height={0}` = horizontal); `flipH` inverte a diagonal e as pontas acompanham. Setas: `startArrow`/`endArrow`.
- **`<Path d viewBox>`**: geometria livre. Sem `width`/`height` tem o tamanho do `viewBox` em pt; com um só, o outro pela proporção; com os dois, estica. Sem `fill` nem `stroke`, pinta de preto (como o SVG). Furo: desenhe o contorno interno no sentido **oposto** ao externo.
- **`<Icon src="./icones/user.svg">`**: SVG só com `path/rect/circle/ellipse/line/polygon/polyline` e cores sólidas vira formas (um objeto por traço); com gradiente, máscara, `transform`, opacidade, texto, `<use>`, `<defs>`… vira **imagem** (`icon-rasterized`, info). `currentColor` (e preto) assumem `color`, que herda a cor do texto do pai: `<Box color="#2F6FED"><Icon …/></Box>`. Ícone não tem caixa: fundo/borda num `Icon` → `css-not-emitted`; envolva num `Box`. Ícones prontos (MIT): `examples/assets/icons/`.
- **`<Connector from="a" to="b">`**: calculado **depois** do layout, por cima de todos os nós; não ocupa espaço nem empurra nada. Pode ficar em qualquer lugar do slide (fora dos Box costuma ser mais legível). Âncora = meio do lado; `auto` (padrão) escolhe o par de lados mais próximo. `route="elbow"`: lados opostos → 3 segmentos com a dobra no meio; lados de eixos diferentes (`right` → `top`) → um L; lados **iguais** (`bottom` → `bottom`, laço de volta) → a dobra sai 16 pt para fora dos dois nós; cotovelo alinhado vira reta. Padrão `route="straight"`; linha `#333333` de 1,5 pt (não herda a cor do texto). Não conta no `gap` nem em nenhuma soma de layout. **Rótulo**: uma linha, centrado no meio do segmento mais longo, com 3 pt de respiro; num vão menor que o rótulo + ~20 pt a linha some atrás dele: deixe ≥ 40 pt entre nós com rótulo (no grid: largura da coluna − largura do nó). **Não desvia de obstáculos**: escolha `fromSide`/`toSide` para a linha não atravessar cartões.

### Gradiente (nativo no PPTX)

`backgroundImage` (ou `background`) aceita gradiente em Slide, Box (com `borderRadius`, borda, `shape`), Shape e Text:

- `linear-gradient(<direção>, cor [pos%], cor [pos%], …)`: direção = ângulo (`90deg`, `0.25turn`; 0deg aponta para cima, sentido horário) ou `to right | to bottom | to top left…`; sem direção = `to bottom`. 2+ paradas; cor em hex, rgb()/rgba() ou nome; alfa funciona. `cor 0% 50%, outra 50% 100%` dá corte seco.
- `radial-gradient(circle, cor [pos%], …)`: círculo do centro até os cantos.

Ex.: `<Slide background="linear-gradient(135deg, #2A2F9E, #0B1020)">`, `<Box borderRadius={16} backgroundImage="linear-gradient(to right, #2A2F9E, rgba(42,47,158,0))" />`.

O gradiente substitui o `backgroundColor` do mesmo nó (declare os dois: o lint e o contraste usam a cor). Não saem (viram `css-not-emitted`): `conic-gradient`, `repeating-*`, radial em elipse ou com `at …`/tamanho, posição em px, mais de um gradiente no mesmo fundo. `defineLayout({ background })` aceita só cor ou imagem.

### Ordem de pintura (`zIndex`)

Como no browser: os nós em fluxo pintam na ordem do código; um nó **posicionado** (`position`), com `zIndex`, `opacity < 1` ou `rotate` sobe de camada. `zIndex` negativo pinta **antes** (atrás) do fluxo; sem `zIndex` (ou 0), depois; positivo, por último. Por isso **decoração absoluta precisa de `zIndex={-1}`**, senão cobre o conteúdo:

```tsx
<Shape kind="ellipse" position="absolute" right={-120} top={-120} width={360} height={360} backgroundColor="#101B33" zIndex={-1} />
```

**Decoração entre camadas** (acima do fundo e de um fio, abaixo do texto): todo `zIndex={-1}` pinta antes do fluxo, então um fio em fluxo (`borderTop`, um rodapé) passa por cima de uma decoração absoluta. Para a decoração ficar acima dele e abaixo do texto, suba o texto em vez de descer a decoração: a decoração com `zIndex={0}` (ou sem) e o conteúdo que deve ficar na frente com `position="relative" zIndex={1}`. Ou tire o fio só naquele slide (o rodapé por slide, §4).

### Baseline (`alignItems="baseline"`)

Numa row (`display="flex"`), `alignItems="baseline"` (ou `alignSelf="baseline"`) alinha os filhos pela **linha de base da 1ª linha de texto**. É o jeito certo de pôr um rótulo pequeno ao lado de um valor grande, sem calcular deslocamento (continua certo se o fit encolher o valor):

```tsx
<Box display="flex" alignItems="baseline" gap={10}>
  <Text fontSize={44} fontWeight="bold">52,4</Text>
  <Text fontSize={14} fontWeight="bold" color="#1E9E6A">▲ +14,2%</Text>
</Box>
```

Baseline de cada filho: `Text` = 1ª linha; `Box` = a do 1º filho em fluxo; `Image`/`Shape` = a **base** (borda de baixo). Um marcador `Shape` numa row com baseline fica assentado na linha (baixo para um círculo): para marcador de lista use `alignItems="flex-start"` com `marginTop`, como o `Bullets` (§5).

### Paginação (`Box paginate`)

`<Box paginate>` divide os **filhos em fluxo** do Box entre slides quando não cabem: a 1ª parte leva os primeiros itens que cabem, e o resto continua num **clone do slide** (mesmo título, fundo, decoração e `notes`). É a saída para lista longa sem encolher a fonte.

- **Um por slide** (dois → erro de estrutura `Só um <Box paginate> por slide; encontrados 2`; um Box e um `Text paginate` ou `Table paginate` também contam), e **não** em `position="absolute"`. Para **texto corrido** que continua no próximo slide, use `<Text paginate>` (§4). Use numa coluna: numa row a divisão é por colunas estreitas.
- Enquanto pagina, os `Text` dentro do Box **não encolhem**; o resto do slide encolhe normalmente. Coube tudo → nada muda.
- Os paths dos itens **não mudam** nas partes: o 8º item é `Box[7]` na parte 2 também.
- Cada parte é um slide no `.pptx`, no overview e nos diagnósticos; a 1ª recebe `slide-continued` (info) com `data.parts`.
- **Partes desequilibradas:** a divisão é gulosa (12 itens podem virar 10 + 2). Aumente `fontSize`/`gap` dos itens no breakpoint em que sobrou espaço e confira a contagem na mensagem do `slide-continued` ("7 de 12 itens no 1º, 5 no 2º").
- **Só primitivas:** `<Slide …><Text>Título</Text><Box paginate flex={1} gap={12}>{itens}</Box><Text marginTop="auto">Rodapé</Text></Slide>`. Título e rodapé (irmãos do Box) se repetem em cada parte; `flex={1}` no Box dá a ele a altura que sobra.
- **Nada cabe** (nem o 1º item): o slide fica inteiro, o shrink volta e saem os diagnósticos normais. **Limite de 10 partes:** a 10ª leva o resto e recebe `box-overflow`.

### Regras de flex e grid que mais importam

- **Colunas iguais:** grid (`display="grid" gridTemplateColumns="repeat(3, minmax(0, 1fr))"`) ou, numa row, `flex={1}` em cada filho. Nunca `width="33%"` + `gap` (soma mais de 100%).
- **`1fr` × `minmax(0, 1fr)`:** como no CSS, `1fr` nunca fica menor que a palavra mais longa da coluna; um valor como "R$ 52.400.000,00" alarga a coluna e empurra o grid para fora do slide (`box-overflow`). Com `minmax(0, 1fr)` as colunas ficam iguais e o texto encolhe nelas. Use `1fr` para conteúdo curto, `minmax(0, 1fr)` para cartões com valores.
- **Proporção 2:1:** `gridTemplateColumns="2fr 1fr"` ou `flex={2}` e `flex={1}`.
- **Ocupar o resto da altura:** `flex={1}` no Box do corpo. **Empurrar para o fim:** `marginTop="auto"` no último filho (rodapé), sem Box de enchimento.
- **Text numa row:** `flex={1}` para ele ocupar a largura que sobra e quebrar linha nela. **Só em row**: numa coluna, `flex={1}` num Text pode colapsá-lo (§9).
- **Tamanho que não pode encolher** (ícone, marcador): `flexShrink={0}` (o padrão é 1, como no CSS).
- **`flex={0}` não é "sem flex":** como no CSS, vira `flex: 0 1 0%` (base 0): num Text, a área fica com 0 pt e sai `text-overflow`. Para "não cresce", `flexGrow={0}`; responsivo: `flexGrow={{ base: 0, tall: 1 }}`, nunca `flex={{ base: 0, … }}`.
- **Grid que vira uma coluna no 4:3:** dê também `gridTemplateRows` com `minmax(0, 1fr)` por linha (`{ base: 'minmax(0, 1fr)', tall: 'repeat(3, minmax(0, 1fr))' }`); linhas `auto` crescem com o conteúdo e estouram.

### Container (layout que depende do espaço medido)

`Container` é um `Box` cujo filho é **uma função do espaço que ele recebeu**. A engine faz o layout, mede a área de conteúdo do `Container` e só então chama a função: o conteúdo decide a forma pelo espaço **dele**, não pelo tamanho do slide. É a "container query" do pptsx.

```tsx
import { Box, Container, Text } from 'pptsx';

<Container flex={1} gap={12}>
  {(box) => (
    <Box display="grid" gap={12} flex={1}
      gridTemplateColumns={box.pick({ base: 'repeat(3, minmax(0, 1fr))', narrow: 'minmax(0, 1fr)' })}>
      {itens.slice(0, box.short ? 3 : 6).map((item) => (
        <Text fontSize={box.pick({ base: 18, small: 14 })}>{item}</Text>
      ))}
    </Box>
  )}
</Container>
```

| `box` | o que é |
|---|---|
| `box.width`, `box.height` | a área de conteúdo do `Container`, em pt (já sem `padding` e borda) |
| `box.aspect` | `width / height` (0 quando a altura é 0) |
| `box.narrow`, `box.short` | largura < 480 pt; altura < 240 pt |
| `box.pick({ base, narrow?, short?, small? })` | escolhe pelo espaço: `small` quando é estreito **e** baixo (senão `narrow`, depois `short`); `narrow` ou `short` quando é só um dos dois; senão `base`. Valor sem `base` volta como veio |
| `box.slide` | o `ctx` do slide (`name`, `width`, `height`, `aspect`, `scale`, `pick`), para combinar com `tall`/`wide` |

**Quando usar:** um mesmo componente aparece em espaços diferentes (slide inteiro, meia coluna, célula de grade) e precisa mudar a **estrutura**: quantas colunas, quantos itens, com ou sem legenda, qual tamanho de variante. Para mudar um valor pelo **formato do slide**, use um valor responsivo (`{ base, tall, wide }`, §2) ou `ctx.pick`: é mais barato e não precisa de medida. `Container` aceita as props de `Box` (menos `paginate` e `placeholder`) e pinta como ele (`backgroundColor`, `border`, `padding`…).

**Contenção de tamanho, a regra que explica as armadilhas:** o tamanho do `Container` vem **do pai e das props** (`flex`, `width`/`height`, célula de grid), **nunca do conteúdo**. Para a medida, ele vale como um `Box` vazio.

- **Altura 0 numa coluna sem `flex` nem `height`:** o pai dá a largura (a coluna estica), mas a altura viria do conteúdo, que o `Container` não tem → `container-unsized` (warning) e `box.height === 0`. Dê `flex={1}` (num pai com altura definida), `height`, ou ponha-o numa célula de grid com tamanho. Numa row, o mesmo vale para a largura.
- **O pai também precisa de tamanho:** `flex={1}` dentro de um `Box` cuja altura vem do conteúdo não mede nada; dê `flex={1}` na cadeia toda até o `Slide`.
- **O `Container` tem de ser o item do flex/grid:** se um componente o embrulha em outro `Box`, é esse `Box` que recebe o espaço. Repasse `flex`/`width` ao próprio `Container` (e `minWidth={0}`/`minHeight={0}` quando ele precisa poder encolher).
- **O filho é uma função, e só uma:** `<Container>{(box) => …}</Container>`. Elementos soltos como filhos são erro de estrutura (`<Container> precisa de uma função como filho`).
- **O conteúdo que não cabe estoura**, como em qualquer `Box` de tamanho fixo (`box-overflow`, `text-overflow`): a função recebeu a medida, então use-a para caber (menos itens, fonte menor).
- **Aninhar custa:** cada nível de `Container` dentro de `Container` é uma passada de layout a mais, até 3 níveis; além disso o de dentro fica vazio com `container-depth` (error). Meça uma vez, no nível de fora, e passe `box` para baixo.
- **Não combina com `paginate`:** um `Container` dentro de um `Box paginate` é erro de estrutura (a paginação divide o conteúdo depois da medida).
- **A função é pura:** ela pode rodar mais de uma vez (uma por medida) e o resultado fica em cache; não conte chamadas nem dependa de ordem.

## 4. Texto

| prop | tipo | padrão | nota |
|---|---|---|---|
| `fontSize` | pt | 18 | herda |
| `fontWeight` | `'normal' \| 'bold'` ou número 1–1000 | `'normal'` | usa a face registrada mais próxima (regra do CSS); sem face a até 100 do pedido → `font-weight-fallback` (ver "Pesos") |
| `fontStyle` | `'normal' \| 'italic'` | `'normal'` | |
| `color` | cor | `'#000000'` | herda |
| `fontFamily` | string | `'Arial'` | família registrada em `fonts`; de fábrica **só Arial**; não registrada = `font-missing` (ver "Fontes") |
| `textAlign` | `'left' \| 'center' \| 'right'` | `'left'` | |
| `lineHeight` | `'normal'` ou número | `'normal'` | **como no CSS**: `'normal'` = altura natural da fonte (≈ 1,15 × `fontSize` no Arial); número = múltiplo do `fontSize` (`1.2` em 20 pt = 24 pt por linha) |
| `letterSpacing` | pt | 0 | espaço extra entre letras (rótulos em caixa alta: `letterSpacing={2}`) |
| `textTransform` | `'uppercase' \| 'lowercase' \| 'capitalize'` | — | aplicado antes de medir |
| `textDecoration` | `'underline' \| 'line-through'` | — | não herda; também por trecho (`Span`) |
| `fit` | `'shrink' \| 'truncate' \| 'error'` | `'shrink'` | o que fazer se não couber |
| `minSize` | pt | `max(floor(fontSize × 0.75), 10)` | piso do `shrink`; abaixo de 10 só se você passar explícito (`text-illegible`) |
| `maxLines` | número | — | corta com `…` após N linhas |
| `nowrap` ou `whiteSpace="nowrap"` | | — | nunca quebra: cada parágrafo é uma linha (valores, rótulos curtos) |

- **Quebra de linha é automática**, pela largura da área de conteúdo do Text (frame − borda − padding). `\n` só separa **parágrafos**: `<Text>{'Primeiro.\nSegundo.'}</Text>`.
- `lineHeight={1}` deixa a linha **mais baixa** que a natural (o texto fica apertado); para mais ar use 1.3–1.5. Omitir = `'normal'`.
- Um `Text` aceita caixa e pintura: `padding`, `backgroundColor`, `border*`, `borderRadius`. Numa row ele fica com a largura do conteúdo (pílula/tag).
- Filhos são concatenados sem separador: `<Text>Gerado em {ctx.name}.</Text>` funciona.
- Políticas de `fit`:
  - `shrink` (padrão): procura o **maior** tamanho entre `fontSize` e `minSize` em que o texto cabe; também reage a **palavra partida** (palavra mais larga que a linha). Textos da mesma **instância** de componente (os itens de uma lista, o rótulo, o valor e a variação de um cartão de KPI) encolhem **juntos**; outra instância só encolhe se ela mesma não couber. Coube → `text-shrunk` (info). Não coube no mínimo → `text-overflow` (error). Palavra ainda partida no mínimo → `text-word-broken` (warning).
  - `truncate`: corta a última linha visível com `…` → `text-truncated` (warning).
  - `error`: não ajusta; se estourar → `text-overflow` (error).

**`lineHeight` numérico no Keynote:** o passo entre linhas sai exato quando `lineHeight × fontSize` é inteiro (fracionário é truncado, até −0,8 pt por linha), e a 1ª baseline fica em ≈ 0,8 × espaçamento, não na meia-entrelinha do CSS: com `lineHeight ≥ 1.5` o texto desce até ~2 pt em relação ao preview. Prefira `'normal'` (padrão) ou 1.2; para espaço entre parágrafos use `gap`/`margin`.

**Grupo de fit (`fitGroup`).** Por padrão, um texto `nowrap` (ou com palavra partida) encolhe sozinho até caber: numa fileira de indicadores cada número sai de um tamanho. Dê o mesmo `fitGroup="nome"` aos Text que devem ficar iguais, ou ponha `fitGroup` no `Box` que os contém (os Text de dentro herdam; um Text com outro `fitGroup` sai do grupo):

```tsx
<Box display="grid" gridTemplateColumns="repeat(4, minmax(0, 1fr))" gap={12}>
  {stats.map((s) => <Text fontSize={36} minSize={14} nowrap fitGroup="stats">{s.value}</Text>)}
</Box>
```

- Vale para os Text do **mesmo slide** com o mesmo nome e `fit="shrink"` (com `paginate`, cada slide gerado iguala os seus).
- O grupo encolhe pela **mesma escala**, a do texto que menos coube (por altura, por `nowrap` ou por palavra partida). Corpos de partida iguais terminam no mesmo corpo; diferentes mantêm a proporção (36 e 18 pt viram 24 e 12 pt).
- O piso é o do membro que menos pode encolher (o maior `minSize ÷ fontSize`). Se nem ali couber, quem não coube dá `text-overflow` como sempre.
- Se o Box com `fitGroup` também tem legendas, elas entram no grupo e encolhem junto; para igualar só os números, ponha `fitGroup` direto neles.

### Rich text (`Span`, `B`, `I`)

```tsx
import { B, I, Span, Text } from 'pptsx';

<Text fontSize={20} color="#1B2A4A">
  Receita <B>subiu 14%</B> em <Span color="#2F6FED" fontStyle="italic">todas</Span> as regiões,{' '}
  <I>exceto</I> no Norte (<Span textDecoration="line-through">meta antiga</Span>).
</Text>
```

- `Span`/`B`/`I` só existem **dentro de `Text`**. Fora dele → erro de estrutura `<Span> só pode aparecer dentro de <Text>`.
- Por trecho mudam `fontWeight`, `fontStyle`, `color`, `textDecoration`, `fontSize`, `fontFamily`, `verticalAlign` e `href`. A **entrelinha** é do `Text` inteiro; com `fontSize` por trecho, a linha em que o trecho cai cresce para caber (maior ascendente + maior descendente da linha). Número grande colado num rótulo pequeno: `<Text fontSize={14}>Satisfação de <Span fontSize={32}>4,8</Span> de 5</Text>`; para blocos separados, dois `Text` numa row com `alignItems="baseline"` (§3).
- O trecho herda o estilo do `Text`; o `Span` mais interno vence: `<Text fontWeight="bold">Total: <Span fontWeight="normal">acima da meta</Span></Text>`.
- **Espaços em JSX:** uma quebra de linha **no código** encostada num elemento some: `Receita` numa linha e `<B>subiu</B>` na seguinte vira "Receitasubiu". Mantenha o espaço na mesma linha ou use `{' '}`.

### Sobrescrito e subscrito (`Sup`, `Sub`)

```tsx
<Text fontSize={18}>Área de 52 m<Sup>2</Sup>, emissão de CO<Sub>2</Sub> e receita recorde<Sup>1</Sup>.</Text>
```

O trecho sai a 2/3 do corpo (o PowerPoint/Keynote reduzem sozinhos) e deslocado (30 % para cima, 25 % para baixo); a linha **não** muda de altura. No Keynote o sobrescrito fica ~0,08 × corpo mais baixo que no preview (1,4 pt a 18 pt).

### Links (`href`)

`href` em `Text`, `Span`, `Image` e `Box`: uma URL com esquema (`"https://…"`, `"mailto:…"`) ou `"slide:N"`, onde **N é o número do slide no seu `<Deck>`** (antes da paginação: a engine aponta para a 1ª parte). O link sai nativo; PowerPoint e Keynote **sublinham** o texto com link (o preview também), na cor do próprio texto. `slide:N` fora do deck → `link-target-missing` (error). Um Box sem fundo com `href` ganha uma área clicável transparente.

### Texto que continua (`Text paginate`)

`<Text paginate>` divide as **linhas** do texto entre clones do slide quando não cabem (como o `Box paginate` faz com itens): mesmo título, fundo e rodapé em cada parte; o texto **não encolhe** enquanto pagina. O corte cai no fim de um parágrafo se a parte ficar ao menos meio cheia; senão, dentro do parágrafo, deixando ao menos 2 linhas dele de cada lado. Dê área ao Text com `flex={1}` numa coluna. Não combina com `maxLines` nem `position="absolute"`, e é um nó paginate por slide (Box **ou** Text). A 1ª parte recebe `slide-continued` (info) com as linhas de cada parte.
- **Parágrafos:** `{'\n'}` separa parágrafos também no meio de rich text (`texto<Sup>1</Sup>{'\n'}próximo`); para um espaço visível entre eles, `{'\n\n'}` (uma linha vazia). `gap`/`margin` só valem entre `Text` diferentes.
- **Partes desequilibradas:** como o corte prefere fim de parágrafo, uma parte pode ficar até meio vazia. Ajuste `fontSize`/`lineHeight` por breakpoint (`fontSize={{ base: 15, tall: 16 }}`) e confira as linhas por parte na mensagem do `slide-continued`.
- Estilos, links (`href` de `Span`/`Sup`) e sobrescritos continuam valendo nas partes seguintes; componentes próprios que devolvem `Span`/`B`/`Sup` podem ser filhos de `Text`.

### Número de slide e rodapé (`SlideNumber`, `Deck footer`)

```tsx
const RODAPE = (
  <Box display="flex" justifyContent="space-between" padding="0 40 12" fontSize={10} color="#64748B">
    <Text>Relatório 2026</Text>
    <SlideNumber format="n / total" />
  </Box>
);

<Deck footer={RODAPE}>…</Deck>
```

- `footer` entra em **todo** slide como uma camada do tamanho do slide com o conteúdo empurrado para a base (não ocupa espaço no fluxo; deixe `padding` inferior no Slide maior que a altura do rodapé — o do exemplo tem ~24 pt, então 40 pt basta — para o corpo não passar por baixo dele). Path: `Slide > Footer > …`.
- O rodapé **herda** o estilo de texto de cada Slide (`color`, `fontFamily`…), como um filho: num slide de fundo escuro com `color="#FFFFFF"`, o rodapé sai branco. Para cor fixa, declare `color` no Box do rodapé.
- `SlideNumber` é o número do slide **no arquivo gerado** (as partes paginadas contam), como campo nativo do PowerPoint (atualiza se alguém reordenar). `format="n / total"` acrescenta o total como texto fixo. Também funciona solto num slide, fora do `footer`.
- **Rodapé por slide:** `<Slide footer={false}>` tira o rodapé do Deck naquele slide (a capa, o encerramento); `<Slide footer={<Outro />}>` troca só ali. Num layout, `defineLayout('Capa', { placeholders, footer: false }, …)` vale para todos os slides dele; o `footer` do próprio Slide vence o do layout. Um DS entrega o rodapé da marca pronto (`<Deck footer={<Rodape />}>` no `starter.tsx`) e tira dos layouts de capa e encerramento.

### NBSP e `nowrap`

**NBSP** (U+00A0) cola duas palavras: a linha nunca quebra nele. Use entre número e unidade ("R$ 52,4 mi"). No texto JSX: `R$&nbsp;52,4&nbsp;mi`; em strings JS (props como `items`, `value`): `'R$ 52,4'` (`&nbsp;` dentro de string sai literal).

**`nowrap`**: o texto nunca quebra. Se a linha não couber, `fit="shrink"` reduz até `minSize`; se ainda não couber, vem `text-overflow` com `data.axis: "width"`. Numa row, o `Text` com `nowrap` não encolhe abaixo da largura da linha: os irmãos é que encolhem.

### Fontes

De fábrica só existe **Arial** (medida com a Liberation Sans embutida no binário, mesmas métricas; o arquivo sai com `Arial`). Outras famílias são registradas em `fonts` na config (`pptsx.config.ts`), **uma entrada por face**:

```ts
export default defineConfig({
  fonts: [
    { family: 'Inter', weight: 'regular', file: './fonts/Inter-Regular.ttf' }, // com file: relativo à config
    { family: 'Inter', weight: 'bold', file: './fonts/Inter-Bold.ttf' },
    { family: 'Arial', weight: 'regular' },                  // sem file: fonte do sistema
    { family: 'Arial', weight: 'bold' },                     // fonts SUBSTITUI o padrão: registre Arial se o deck ainda a usa
  ],
});
```

- Sem `file`, a engine procura a família nas pastas de fontes do sistema. Não achou: a CLI imprime `▲ fontes não encontradas no sistema: Inter bold` e todo `Text` que usa a face recebe `font-missing` (error).
- Itálico sem face `italic: true` registrada é medido com a face reta.
- **Pesos:** registre cada peso como uma face (`{ family: 'Inter', weight: 300, file: … }`, `weight: 600`…; `'regular'` = 400 e `'bold'` = 700). `fontWeight` escolhe a face mais próxima pela regra do CSS (500 tenta 400; 600 tenta 700 antes de descer). Fora de 400/700 o `.pptx` usa o nome da própria face (`Inter SemiBold`): aparece certo onde a fonte está **instalada** ou embutida (`--embed-fonts`, só PowerPoint); sem ela, o renderizador cai para a família base. Peso sem face a até 100 → `font-weight-fallback` (warning) e o texto sai com a face mais próxima.
- **Fontes de um DS:** `createDs({ fonts })` (§5) declara as faces da marca; o deck que registra o DS em `ds` as herda sem repeti-las em `fonts` (a face que a config registrar vence). No DS, use `file` absoluto, relativo ao módulo: `new URL('../fonts/Inter-Regular.ttf', import.meta.url).pathname`.
- `--embed-fonts` (§7) embute as faces no `.pptx`, mas **só o PowerPoint usa** (o Keynote ignora). Só TrueType de uma face (`.ttf`) com licença que permite embed; o resto gera `font-not-embeddable`.

**Escala por tamanho de slide.** O corpo é em pt do slide, e o slide é mostrado do tamanho da tela: o mesmo 16 pt aparece 25% menor num `wide` (960 pt de largura) do que num `16x9` (720 pt). Um guia de marca pensado para 720 pt pede corpos 1,33× maiores no `wide`:

| papel | 16x9 / 4x3 (720 pt) | wide (960 pt) |
|---|---|---|
| título de slide | 28–36 | 36–48 |
| corpo | 16–20 | 21–26 |
| rótulo, legenda | 11–13 | 13–16 |
| rodapé | 9–10 | 11–12 |

O lint confere isso se o deck disser onde vai ser visto: `target: 'projetor' | 'tela' | 'celular'` na config (ou no `createDs`) liga o `text-small` (mínimos de 18, 10 e 22 pt num slide de 720 pt).

## 5. Design systems: componentes, tokens e tema ficam fora do núcleo

O pptsx é a base, como o React é a base de bibliotecas de componentes: **o núcleo não tem marca**. Tokens, tema, layouts de slide e componentes vivem num design system (DS): um módulo TS à parte (uma pasta do projeto, a pasta `ds/` de uma skill, ou um pacote), ligado ao núcleo só pela API pública. O binário executa o código do DS como executa o deck, e traz dentro dele o **`@pptsx/ds-kit`**, as funções para escrever um DS: `import … from '@pptsx/ds-kit'` funciona numa pasta sem `node_modules`.

### O design system do binário (`@pptsx/ds`)

Vem dentro do `pptsx-rs`: o import funciona em qualquer pasta, sem `init`, sem `pptsx.config.ts` e sem instalar nada. É neutro (papel branco, tinta quase preta, fios finos, um destaque) e serve para `16x9`, `4x3` e `wide`.

```tsx
import { Bullets, Content, Cover, Deck, Stats, defineDeck } from '@pptsx/ds';

export default defineDeck(() => (
  <Deck>
    <Cover title="Resultados do quarto trimestre" subtitle="Apresentação ao conselho" date="Março de 2026" />
    <Content title="Receita cresceu acima do custo" kicker="Indicadores" align="bottom">
      <Stats items={[{ value: 'R$ 52,4 mi', label: 'Receita líquida', note: '+14,2% sobre o T3' }, { value: '18,6%', label: 'Margem operacional' }]} />
    </Content>
    <Content title="Três frentes puxaram o trimestre" kicker="Operação">
      <Bullets items={[{ title: 'Malha Sul', text: 'Duas rotas novas reduziram o prazo em um dia.' }, { title: 'Contratos anuais', text: 'Onze clientes migraram do frete avulso.' }]} />
    </Content>
  </Deck>
));
```

| | componentes |
|---|---|
| slides inteiros (filhos do `Deck`) | `Cover`, `Section`, `Content`, `Closing` |
| blocos (filhos de um `Content`) | `Bullets`, `Stats`, `BigNumber`, `Columns`, `Steps`, `Quote`, `Graph` (as props do `Chart`), `DataTable` (as da `Table`), `Split` (dois blocos: `left` e `right`) |

- O `Deck` é o do `@pptsx/ds`, não o do `pptsx`: ele grava as cores no tema do arquivo.
- **Marca:** `const { Deck, Cover, Content, Stats } = brand({ accent: '#E30613', mode: 'dark', org: 'Aurora', font: 'Inter' })` devolve os mesmos componentes com os tokens da marca (tudo opcional; `mode` é `'light'` ou `'dark'`). `brand()` também devolve `tokens` (`tokens.color.ink`, `dim`, `line`, `soft`, `accent`, `paper`) para o que você montar com primitivas.
- Prop com nome errado ou faltando é `deck-error` com o conserto ("Você quis dizer `title`?"); lista maior do que o componente desenha também.
- As props de cada componente, com exemplo: `references/ds.md` da skill, ou MCP `guide({ source: '@pptsx/ds' })`. `pptsx-rs init <pasta>` cria um deck que já o usa; `init --no-ds` cria o de primitivas.

**Usar um DS próprio:** importe os componentes pelo caminho do módulo (`import { Content, Stat, tokens } from '../ds/src/index.ts'`, relativo ao deck) ou pelo nome do pacote. As props de cada componente estão no `references/ds.md` da skill e no MCP: `guide({ source: '<nome do DS>' })` e `schema({ source: '<nome do DS>', primitive: 'Stat' })` (tipo, obrigatória ou não, descrição e padrão, lidos das interfaces de props do DS). Registre o DS na config para as regras dele entrarem no `pptsx-rs lint` e o tema no arquivo:

```ts
// pptsx.config.ts
import { defineConfig } from 'pptsx';
import { ds } from '../ds/src/index.ts';
export default defineConfig({ ds: [ds], theme: ds.theme });
```

`pptsx-rs init <pasta> --ds <caminho|pacote>` cria o deck (um slide por componente com exemplo), essa config e o `tsconfig.json`, com os caminhos certos.

**Escrever um DS** (tudo roda no binário):

```tsx
// ds/src/index.tsx
import { Box, Text, type Children } from 'pptsx';
import { createDs, colorsFromTokens, defineComponent, defineTokens, themeOf } from '@pptsx/ds-kit';

export const tokens = defineTokens({
  color: { ink: '#1B2A4A', paper: '#FFFFFF', accent: '#2F6FED' },
  type: { body: 16, title: 28 },
  space: { md: 16 },
});
export const theme = themeOf(tokens, { colors: { dark1: 'color.ink', light1: 'color.paper', accent1: 'color.accent' } });

export interface CardProps {
  /** Título do cartão, numa linha. */
  readonly title: string;
  /** Destaca o cartão com a cor de acento. */
  readonly highlight?: boolean;
  readonly children?: Children;
}

export const Card = defineComponent<CardProps>(
  { name: 'Card', ds: 'acme', catalog: [{ name: 'padrão', props: { title: 'Receita' } }] },
  ({ title, highlight = false, children }) => (
    <Box padding={tokens.space.md} gap={8} borderRadius={8} backgroundColor={highlight ? tokens.color.accent : tokens.color.paper}>
      <Text fontSize={tokens.type.title} fontWeight="bold">{title}</Text>
      {children}
    </Box>
  ),
);

export const ds = createDs({
  name: 'acme',
  version: '1.0.0',
  components: [Card],
  theme,
  rules: [colorsFromTokens('acme/cores', tokens)],
});
```

| gancho | o que faz |
|---|---|
| `defineComponent<Props>({ name, ds?, tags?, guide?, catalog? }, fn, defaults?)` | o nome vai no path (`Slide > Card[0]`) mesmo com função anônima; o `meta` chega ao nó resolvido (`node.component`), onde as regras o leem. O binário lê `Props` (interface ou `type`), o JSDoc de cada prop e os padrões da desestruturação para montar o schema; `catalog` dá os exemplos (e os slides do `init --ds`) |
| `defineTokens({ color, type, space… })` | congela os tokens, normaliza as cores para `#RRGGBB` e dá `tokens.tokenAt('color.ink')` e `tokens.scale('type.body', 1.25)` |
| `themeOf(tokens, { colors, fonts? })` | o tema do arquivo a partir dos tokens (os 12 slots de §2 "Arquivo para editar"); `checkTheme`/`contrastOf`, `AA_TEXT` e `AA_LARGE` conferem contraste WCAG |
| `createVariants({ base, variants, defaults })` | variantes de props, inclusive responsivas (`variants({ size: { base: 'md', tall: 'lg' } })`) |
| `slot(valor, padrão)`, `filledSlots(props, nomes)` | conteúdo opcional de um componente (aside, rodapé) |
| `mapResponsive(valor, fn)` (de `pptsx`) | deriva props de um valor responsivo chave a chave (`mapResponsive(size, (s) => s * 0.7)`): o componente segue o breakpoint sem receber `ctx`. Para decidir **estrutura** (quantos filhos), receba `ctx` e use `ctx.pick`, ou meça com `Container` (§3) |
| `defineRule(id, severity, (node, ctx) => achados)` | regra do DS no `pptsx-rs lint` (`ctx.component`, `ctx.slide`, `ctx.path`, `ctx.theme`, `ctx.size`, `ctx.parent`; o `node` abaixo da tabela); entra pelo `rules` do `createDs` ou por `lint: { rules }` na config. Prontas: `colorsFromTokens`, `fontsFromTheme`, `maxChildren`, `onlyOnSlide` |
| regra de deck: `{ id, severity, checkDeck(deck, ctx) }` | vista do deck inteiro, uma vez por tamanho: `deck.slides` são os slides resolvidos (`component`, `props`, `css`, `children`, `sourceSlide`); devolve `{ message, slide?, path?, severity? }`. Para ritmo (três slides seguidos com o mesmo layout, deck sem encerramento). Uma regra pode ter `check`, `checkDeck` ou os dois |
| `node.props` numa regra | os nomes que o autor escreve (`fontSize`, `fontFamily`, `fontWeight`, `fontStyle`, `textAlign`, `backgroundColor` de Shape) e `fittedFontSize` (o corpo depois do fit); os nomes da 0.x (`size`, `font`, `weight`, `fill`) continuam como alias |
| `createDs({ name, version, components, rules, theme, tokens?, guide?, schema?, fonts?, sizes? })` | o manifesto: o lint lê as regras, o MCP e a skill leem o guia e o schema (`pptsx-rs mcp --ds <caminho>` ou `ds` na config). `guide` é um markdown ou partes `{ title, markdown }`; sem ele, junta os `meta.guide` dos componentes; com `tokens`, as cores deles deixam de aparecer como `off-theme-color` no lint. `fonts` (faces da marca, §4 "Fontes") e `sizes` (os tamanhos para que o DS foi desenhado, ex.: `['wide', '4x3']`) valem para o deck que registra o DS: a config vence quando define os dela |

- **Sem `npm`:** `pptsx-rs init`/`types` gravam os tipos de `pptsx` e de `@pptsx/ds-kit` em `.pptsx/types/`, e o editor confere o DS e o deck. O `@pptsx/ds-kit` do binário vence um que esteja em `node_modules`.
- **O que o código de um DS pode usar:** o mesmo subconjunto do deck (funções puras, sem classes nem `async`); `node:fs` só para **ler** arquivos da própria pasta do DS (um `guide.md`, por exemplo). Caminho relativo em `node:fs` vale a partir do módulo que chama, como `import`; para passar adiante (fonte, ícone), use `new URL('./x', import.meta.url).pathname`.
- **Deck inicial do `init --ds`:** um `starter.tsx` na pasta da entrada do DS (ou na de cima) vira o `deck.tsx`, com `{{ds}}` trocado pelo import: é o lugar de um deck de exemplo que segue as regras do DS (capa, conteúdo, fechamento). Sem ele, o `init` monta um catálogo: um slide por componente com caso de catálogo, e o componente que já é um slide inteiro (devolve `<Slide>`) entra direto no `<Deck>`.
- **Skill de um DS:** `pptsx-rs skill --ds <pasta do DS> --name <nome> --out <pasta>` gera uma skill autocontida: o binário em `bin/`, o DS em `ds/`, `references/ds.md` (assinatura, exemplo e props de cada componente) e as entradas do MCP já com `--ds`. Uma pasta `skill/` na raiz do DS entra na skill: `skill/SKILL.md` substitui o `SKILL.md` genérico (o frontmatter dele dá nome e descrição; `{{bin}}` e `{{ds}}` viram os caminhos) e `skill/references/*.md` são copiados para `references/`.

### Layout do arquivo (`defineLayout`, `placeholder`)

Um componente que devolve `<Slide>` pode virar um **layout do arquivo**: no PowerPoint, "Novo slide" oferece o layout e "Redefinir slide" realinha os placeholders.

```tsx
import { Box, Slide, Text, defineLayout, type Children } from 'pptsx';

export const Conteudo = defineLayout('Conteúdo', {
  placeholders: ['title', 'body'],
  // Fixo no master: o usuário não arrasta sem querer. Posicione com position="absolute".
  fixed: <Text position="absolute" left={40} bottom={14} fontSize={11}>ACME · Confidencial</Text>,
}, ({ title, children }: { title: string; children?: Children }) => (
  <Slide padding="40 40 56" gap={20}>
    <Text placeholder="title" fontSize={32} fontWeight="bold">{title}</Text>
    <Box placeholder="body" flex={1}>{children}</Box>
  </Slide>
));
```

- `placeholders`: `'title'`, `'subtitle'`, `'body'`, `'footer'`, `'pictures'` (viram os tipos do PowerPoint) ou outro nome (vira um `body`). Marque **um** nó por nome com `placeholder="…"` (`Text`, `Image` ou `Box`); nome fora da lista do layout, repetido no slide ou `placeholder` num slide sem layout = erro de estrutura.
- A posição e o estilo de cada placeholder no layout vêm do **1º slide** que usa o layout (o frame calculado nesse tamanho). Os outros slides ligam o nó ao placeholder, mas guardam a própria posição.
- `Text`/`Image` marcados ficam **ligados** ao placeholder. `Box` marcado só reserva a área no layout (o conteúdo continua como objetos do slide).
- `fixed` (logotipo, faixa, assinatura) sai no layout do master, atrás do conteúdo; `background` (cor ou `{ image }`) é o fundo do layout.
- **Placeholder opcional:** `placeholders: ['title?', 'body']` (com `?`): o 1º slide do layout pode não ter título sem gerar `placeholder-unused` (o layout do arquivo sai sem ele).
- **Rodapé do layout:** `footer: false` tira o `<Deck footer>` dos slides do layout; um conteúdo troca (§4, "Número de slide e rodapé").
- Sem `defineLayout`, o arquivo fica como antes (sem layouts próprios). Nome do layout único no deck.

### Receita: um DS de marca do zero

Um DS completo de uma marca fictícia (Lumen Energia): tokens, tema, fontes, logo, dois slides inteiros que viram layouts do arquivo, um bloco, uma regra, o deck inicial e a skill do time. Copie a estrutura e troque a marca.

```
lumen/
├── src/index.tsx          ← o DS (abaixo)
├── starter.tsx            ← o deck inicial do `init --ds`
├── skill/SKILL.md         ← opcional: o SKILL.md da skill do time
└── assets/logo.svg, assets/fonts/Inter-Regular.ttf, assets/fonts/Inter-Bold.ttf
```

```tsx file=lumen/src/index.tsx
import { Box, Icon, Slide, Text, defineLayout, type Children } from 'pptsx';
import { colorsFromTokens, createDs, defineComponent, defineTokens, themeOf } from '@pptsx/ds-kit';

export const tokens = defineTokens({
  color: { ink: '#1D1B4B', paper: '#F7F5EF', sun: '#FFC83D', leaf: '#2E7D5B', white: '#FFFFFF' },
  type: { title: 32, body: 18, number: 44 },
  space: { page: 40, gap: 16 },
});
export const theme = themeOf(tokens, { colors: { dark1: 'color.ink', light1: 'color.paper', accent1: 'color.sun', accent2: 'color.leaf' }, fonts: { heading: 'Inter', body: 'Inter' } });

// Arquivos do DS pelo caminho do próprio módulo: valem de qualquer deck e de dentro de uma skill.
const asset = (file: string) => new URL(`../assets/${file}`, import.meta.url).pathname;
const FONT = 'Inter';

export interface AberturaProps {
  /** Título da capa, até ~40 caracteres (2 linhas). */
  readonly title: string;
  /** Linha de apoio: área, data. */
  readonly subtitle?: string;
}

// Slide inteiro: vai direto no <Deck>. defineLayout por cima de defineComponent dá o layout do arquivo
// ("Novo slide" no PowerPoint sai com a marca) e mantém a identidade que o createDs e o catálogo pedem.
export const Abertura = defineLayout('Abertura', { placeholders: ['title', 'subtitle'] }, defineComponent<AberturaProps>(
  { name: 'Abertura', guide: 'Capa do deck, uma por deck: título até ~40 caracteres.', catalog: [{ name: 'padrão', props: { title: 'Plano de expansão 2027', subtitle: 'Diretoria · março' } }] },
  ({ title, subtitle = '' }) => (
    <Slide padding={tokens.space.page} gap={tokens.space.gap} backgroundColor={tokens.color.ink} color={tokens.color.white} fontFamily={FONT} justifyContent="center">
      <Icon src={asset('logo.svg')} size={64} color={tokens.color.sun} />
      <Text placeholder="title" fontSize={tokens.type.title} fontWeight="bold">{title}</Text>
      <Text placeholder="subtitle" fontSize={tokens.type.body}>{subtitle}</Text>
    </Slide>
  ),
));

export interface PaginaProps {
  /** Título do slide, até ~60 caracteres (uma linha em 16:9). */
  readonly title: string;
  readonly children?: Children;
}

export const Pagina = defineLayout('Página', { placeholders: ['title', 'body'] }, defineComponent<PaginaProps>(
  { name: 'Pagina', guide: 'Slide de conteúdo: título até ~60 caracteres; os filhos ocupam o resto do slide.', catalog: [{ name: 'padrão', props: { title: 'Onde estamos' } }] },
  ({ title, children }) => (
    <Slide padding={tokens.space.page} gap={tokens.space.gap} backgroundColor={tokens.color.paper} color={tokens.color.ink} fontFamily={FONT}>
      <Icon src={asset('logo.svg')} size={20} color={tokens.color.ink} position="absolute" right={24} top={20} />
      <Text placeholder="title" fontSize={tokens.type.title} fontWeight="bold">{title}</Text>
      <Box placeholder="body" flex={1} gap={tokens.space.gap}>{children}</Box>
    </Slide>
  ),
));

export interface IndicadorProps {
  /** O número, até ~7 caracteres ("1,2 GW", "99,1%"): em 44 pt cabem 3 por linha em 16:9. */
  readonly value: string;
  /** O que o número mede, em uma ou duas linhas. */
  readonly label: string;
  /** Destaca em verde; no máximo um por slide. */
  readonly highlight?: boolean;
}

export const Indicador = defineComponent<IndicadorProps>(
  { name: 'Indicador', guide: 'Número grande com legenda. Valor até ~7 caracteres, 3 por linha em 16:9 (grid repeat(3, minmax(0, 1fr))) e um por linha no 4:3.', catalog: [{ name: 'padrão', props: { value: '1,2 GW', label: 'capacidade instalada' } }] },
  ({ value, label, highlight = false }) => (
    <Box padding={tokens.space.gap} gap={6} borderRadius={8} backgroundColor={tokens.color.white}>
      <Text fontSize={tokens.type.number} fontWeight="bold" nowrap fitGroup="indicador" color={highlight ? tokens.color.leaf : tokens.color.ink}>{value}</Text>
      <Text fontSize={tokens.type.body}>{label}</Text>
    </Box>
  ),
);

export const ds = createDs({
  name: 'lumen',
  version: '1.0.0',
  components: [Abertura, Pagina, Indicador],
  theme,
  tokens,
  // O deck que registra o DS herda fontes, tamanhos e os padrões de quem edita no PowerPoint.
  fonts: [
    { family: FONT, weight: 400, file: asset('fonts/Inter-Regular.ttf') },
    { family: FONT, weight: 700, file: asset('fonts/Inter-Bold.ttf') },
  ],
  sizes: ['16x9', '4x3'],
  lineBreaks: 'auto',
  embedFonts: true,
  rules: [colorsFromTokens('lumen/cores', tokens)],
});
```

```tsx file=lumen/starter.tsx
import { Box, Deck, defineDeck } from 'pptsx';
import { Abertura, Indicador, Pagina } from '{{ds}}';

export default defineDeck(() => (
  <Deck>
    <Abertura title="Título da apresentação" subtitle="Área · data" />
    <Pagina title="Três números">
      <Box display="grid" gridTemplateColumns={{ base: 'repeat(3, minmax(0, 1fr))', tall: 'minmax(0, 1fr)' }} gridTemplateRows={{ base: 'minmax(0, 1fr)', tall: 'repeat(3, minmax(0, 1fr))' }} gap={16} flex={1}>
        <Indicador value="1,2 GW" label="capacidade instalada" highlight />
        <Indicador value="38" label="usinas em operação" />
        <Indicador value="99,1%" label="disponibilidade" />
      </Box>
    </Pagina>
  </Deck>
));
```

```md file=lumen/skill/SKILL.md
---
name: lumen-deck
description: Apresentações da Lumen Energia (.pptx editável) com a marca: cores, Inter, logo e layouts. Use quando pedirem slides, deck ou apresentação da Lumen.
---

# Decks da Lumen

- Comece com `{{bin}} init <pasta> --ds {{ds}}`: o deck sai do deck inicial da marca, com a config que registra o DS.
- Itere com `{{bin}} check <pasta>/deck.tsx --json` (os tamanhos do DS já valem) e entregue com `{{bin}} build <pasta>/deck.tsx`.
- Componentes, props e limites de texto: `references/ds.md`. Regras do motor: `references/essentials.md`.
```

```
pptsx-rs init deck --ds lumen/src/index.tsx                 # deck.tsx a partir do starter.tsx; config registrando o DS
pptsx-rs check deck/deck.tsx --json                         # sem --size: os tamanhos do DS
pptsx-rs skill --ds lumen --name lumen-deck --out lumen-deck   # a skill do time: binário, DS, fontes, logo e o SKILL.md acima
```

- **Slides inteiros** (`Abertura`, `Pagina`) devolvem `<Slide>` e vão direto no `<Deck>`; o `init --ds` e o `references/ds.md` os marcam assim. `defineLayout` por cima de `defineComponent` (ou o contrário) entra no `createDs`; um `defineLayout` sobre uma função comum não (o `createDs` diz como compor).
- **Arquivos do DS** (logo, fontes, imagens): `new URL('../assets/x', import.meta.url).pathname` dá o caminho absoluto a partir do módulo; `src` relativo num componente do DS seria relativo ao deck de quem usa. SVG vai em `<Icon>` (vira forma; `color` recolore só o preto). Logo de várias cores: `recolor={false}` e, para fundo escuro, uma variante clara do SVG (a cor da marca igual ao fundo some, sem aviso).
- **`fonts`, `sizes`, `lineBreaks`, `embedFonts` no `createDs`** valem para o deck que registra o DS; a config vence quando define os dela.
- **Diga os limites no `guide` de cada componente** (caracteres, itens por linha, em 16:9 e 4:3), no 1º parágrafo: é ele que vai para o índice do `references/ds.md`. Meça antes de escrever: ponha no `catalog` um caso com o texto no limite e confira o PNG nos dois tamanhos (a largura útil desconta padding e o que divide a linha, como o logo). No JSDoc das props também.
- **Título que tem de caber em N linhas:** `maxLines={N}` no `Text` do componente. Texto mais longo vira `text-truncated` (warning) no `check` de quem usa, em vez de quebrar calado e só aparecer no PNG.
- **`{{bin}}` e `{{ds}}`** no `skill/SKILL.md` viram o caminho do binário e o do **arquivo de entrada** do DS dentro da skill (`<pasta-desta-skill>/ds/src/index.tsx`), não o da pasta. O `skill/SKILL.md` só precisa do que é da marca: o gerador acrescenta no fim os fatos do DS (tamanhos, fontes, slides inteiros) e o "Onde achar" das referências.
- **O nó que a regra recebe:** `node.kind` (`'text'`, `'box'`, `'slide'`…), `node.path`, `node.props` (as do autor, já resolvidas para o tamanho; num Text, `fittedFontSize` = o corpo depois do fit), `node.css` (`backgroundColor`, `border.{top,right,bottom,left}.{width,color}`, `outline.color`, `display`, `flexDirection`, `gridTemplateColumns/Rows`, `boxShadow`, `backgroundImage`, `borderRadius`, `opacity`), `node.runs` num Text (`{ text, color }` por trecho) e `node.children`. Devolva `[]` ou `[{ message, path? }]`:

```ts
export const corpoMinimo = defineRule('corpo-minimo', 'warning', (node) =>
  node.kind === 'text' && (node.props.fittedFontSize ?? 99) < 12
    ? [{ message: `Corpo de ${node.props.fittedFontSize} pt; a marca pede 12 ou mais.` }]
    : [], 'Texto da marca com 12 pt ou mais.');
```
- **Medir os limites de cada componente:** `pptsx-rs limits --ds <DS>` monta um deck com textos de 4 a 360 caracteres em cada prop de texto (com o caso do catálogo) e diz, por tamanho, até onde cabe sem reduzir e reduzindo. Rode **antes** de escrever os limites no `guide` do componente (o olho erra pelo `textSafety`) e de novo quando mudar um corpo ou uma margem.
- **Contraste dos tokens:** antes de usar um cinza da marca como texto de apoio, meça: `contrastOf('#8A9099', '#FAFAF7')` (do `@pptsx/ds-kit`) abaixo de 4,5 só serve para texto grande; o `check` acusa `contrast-low` quando o texto existe, mas aí o token já está no DS.
- **O time edita no PowerPoint:** `createDs({ editable: true })` liga `lineBreaks: 'auto'` e `embedFonts` no deck que registra o DS (a config vence); `target` diz onde os decks são vistos (régua do `text-small`).
- **Regra com descrição:** `defineRule(id, severity, check, 'o que ela cobra')`; as prontas (`colorsFromTokens`…) já trazem a delas, e o `references/ds.md` as mostra.
- **O que o DS não cobre** (um cronograma, uma tabela de parcelas): o deck monta com as primitivas e os `tokens` exportados pelo DS, seguindo a §6; o lint cobra as cores fora dos tokens.

## 6. Receitas

Trechos filhos de `<Deck>` dentro de `defineDeck((ctx) => …)`, com os imports da §2 (mais `Image`, `Shape`, `Chart`, `Table`, `Span`, `Sup`, `Sub`, `SlideNumber`, `Path`, `Icon`, `Connector`, `Container` de `'pptsx'` quando usados).

Algumas receitas usam dois componentes pequenos, do tipo que um design system traz prontos (um layout de página e uma lista). Sem DS, declare-os no próprio deck; com um DS, troque pelos componentes dele (as primitivas e o CSS são os mesmos):

```tsx
import { Box, Shape, Slide, Text, type Children } from 'pptsx';

// Página: título e um corpo que ocupa o resto do slide.
const Pagina = ({ title, children }: { title: string; children?: Children }) => (
  <Slide padding={40} gap={20} backgroundColor="#FFFFFF" color="#1B2A4A">
    <Text fontSize={28} fontWeight="bold">{title}</Text>
    <Box flex={1} gap={12}>{children}</Box>
  </Slide>
);

// Lista com marcador; com `paginate`, o que não cabe continua no slide seguinte.
const Lista = ({ items, size = 18, paginate = false }: { items: string[]; size?: number; paginate?: boolean }) => (
  <Box gap={10} fontSize={size} paginate={paginate} flex={paginate ? 1 : undefined}>
    {items.map((item) => (
      <Box display="flex" gap={10} alignItems="flex-start">
        <Shape kind="ellipse" width={8} height={8} flexShrink={0} marginTop={size * 0.4} backgroundColor="#2F6FED" />
        <Text flex={1} minSize={14}>{item}</Text>
      </Box>
    ))}
  </Box>
);
```

### 6.1 Conteúdo com bullets, só primitivas

```tsx
<Slide padding={40} gap={20} backgroundColor="#FFFFFF" color="#1B2A4A">
  <Text fontSize={28} fontWeight="bold" borderLeft="6px solid #2F6FED" paddingLeft={12}>Por que agora</Text>
  <Box gap={10} fontSize={20}>
    {['Mercado cresce 30% ao ano', 'Concorrentes ainda sem produto móvel', 'Time pronto para executar'].map((item) => (
      <Box display="flex" gap={10} alignItems="flex-start">
        <Shape kind="ellipse" width={8} height={8} flexShrink={0} marginTop={7.5} backgroundColor="#2F6FED" />
        <Text flex={1} minSize={14}>{item}</Text>
      </Box>
    ))}
  </Box>
</Slide>
```

### 6.2 Grid de KPIs (3 colunas; 2 em 4:3)

```tsx
<Slide padding={36} gap={16} backgroundColor="#F4F6FA" color="#1B2A4A">
  <Text fontSize={26} fontWeight="bold">Indicadores em grid</Text>
  <Box display="grid" gridTemplateColumns={{ base: 'repeat(3, minmax(0, 1fr))', tall: 'repeat(2, minmax(0, 1fr))' }} gap={16}>
    {kpis.map((k) => (
      <Box backgroundColor="#FFFFFF" borderRadius={10} padding={14} boxShadow="0 3px 10px rgba(27,42,74,0.18)" fontSize={12} color="#5B6680">
        <Text>{k.label}</Text>
        <Text fontSize={30} fontWeight="bold" color="#1B2A4A">{k.value}</Text>
      </Box>
    ))}
  </Box>
</Slide>
```

Linhas `auto` por padrão: cada linha tem a altura do cartão mais alto, e os cartões esticam nela. Para os cartões ocuparem a altura que sobra do slide (qualquer número de linhas): `flex={1}` no grid + `gridAutoRows="minmax(0, 1fr)"`, e `justifyContent="center"` no cartão.

### 6.3 Duas colunas que empilham em 4:3

```tsx
<Pagina title="Receita por região">
  <Box display="grid" flex={1} gap={24}
    gridTemplateColumns={{ base: 'minmax(0, 1fr) minmax(0, 1fr)', tall: 'minmax(0, 1fr)' }}
    gridTemplateRows={{ base: 'minmax(0, 1fr)', tall: 'auto minmax(0, 1fr)' }}>
    <Lista size={18} items={['Sudeste lidera com 52%', 'Sul cresceu 31%', 'Nordeste estável']} />
    <Chart kind="bar" data={dados} />
  </Box>
</Pagina>
```

Um DS costuma trazer isso como um componente de duas colunas. Imagem numa coluna, encolhendo pela altura sem distorcer: `<Image src="./assets/chart.png" width="100%" maxHeight="100%" alignSelf="flex-start" />`. A engine mantém a proporção da imagem mesmo com `width="100%"` + `maxHeight` (no browser isso distorceria; é uma diferença intencional). Numa célula de grid, uma Image sem tamanho fica no início da célula e não estica; `justifySelf`/`alignSelf` posicionam.

### 6.4 Tags com wrap

```tsx
<Box display="flex" flexWrap="wrap" gap={8}>
  {['grid', 'wrap', 'margin auto', 'z-index', 'herança'].map((tag) => (
    <Text fontSize={13} padding="5 12" backgroundColor="#E8EEFC" color="#2F6FED" borderRadius={12}>{tag}</Text>
  ))}
</Box>
```

Cada `Text` com padding e fundo vira uma pílula da largura do conteúdo; o que não cabe na linha desce.

### 6.5 Rodapé no fim do slide

```tsx
<Slide padding={36} color="#1B2A4A">
  <Text fontSize={26} fontWeight="bold">Título</Text>
  <Text fontSize={16} marginTop={12}>Conteúdo…</Text>
  <Text fontSize={11} color="#5B6680" marginTop="auto" paddingTop={8} borderTop="1px solid #CCD3E0">
    Fonte: plataforma de dados, setembro de 2026.
  </Text>
</Slide>
```

`marginTop="auto"` absorve a sobra: o rodapé vai para o fim em qualquer tamanho, sem Box para empurrar.

### 6.6 Decoração atrás do conteúdo

```tsx
<Slide padding={48} justifyContent="center" backgroundColor="#1B2A4A" color="#FFFFFF">
  <Shape kind="ellipse" position="absolute" right={-120} top={-120} width={360} height={360} backgroundColor="#101B33" zIndex={-1} />
  <Box position="absolute" left={0} bottom={0} width="100%" height={8} backgroundColor="#2F6FED" />
  <Box position="absolute" right={70} top={60} width={120} height={120} backgroundColor="#2F6FED" opacity={0.35} rotate={18} borderRadius={14} />
  <Text fontSize={44} fontWeight="bold">Nova fase</Text>
</Slide>
```

`zIndex={-1}` pinta atrás do texto; sem ele a decoração absoluta pinta **por cima**. Absoluto pode sair do slide sem gerar erro. Foto de fundo inteira: `<Slide backgroundImage="url(../assets/foto.png)">`.

### 6.7 Lista longa → `paginate`

```tsx
<Pagina title="Doze pontos de atenção para o Q4">
  <Lista paginate size={20} items={dozeItens} />
</Pagina>
<Slide padding={48} justifyContent="center"><Text fontSize={40} fontWeight="bold">Obrigado</Text></Slide>
```

Com 12 itens de duas linhas, o 16:9 vira 3 slides com o mesmo título e o 4:3, que é mais alto, vira 2. O encerramento passa a ser o slide 4 (ou 3) da saída. Leia `data.parts` e a mensagem do `slide-continued`; prefira isso a baixar `minSize` até a lista caber.

### 6.8 Gráfico nativo

```tsx
<Pagina title="Receita contra a meta">
  <Chart kind="bar" flex={1} title="Receita recorrente (R$ mi)" legend labels colors={['#2F6FED', '#5B6680']}
    data={{ categories: ['Q4 2025', 'Q1 2026', 'Q2 2026', 'Q3 2026'],
            series: [{ name: 'Realizado', values: [38.2, 41.5, 45.9, 52.4] }, { name: 'Meta', values: [40, 42, 45, 50] }] }} />
</Pagina>
```

Prefira `Chart` a um PNG de gráfico: quem recebe o `.pptx` edita os dados. `kind="line"` para tendência, `kind="pie"` com uma série para composição; os 12 kinds estão em §3 "Gráficos". Para destacar um ponto (a cor da marca no último mês, só o começo e o fim rotulados), §6.21.

### 6.9 Tabela de resultados

```tsx
<Pagina title="Receita por área">
  <Table
    columns={[{ header: 'Área', width: '40%' }, { header: 'Q2 (R$ mi)', align: 'right' }, { header: 'Q3 (R$ mi)', align: 'right' }, { header: 'Δ', align: 'right' }]}
    rows={[['Varejo', '18,6', '22,6', '+21,5%'], ['Crédito', '9,8', '10,4', '+6,1%'], ['Seguros', '6,1', '6,8', '+11,5%']]}
    fontSize={{ base: 14, tall: 16 }}
    header={{ fill: '#1B2A4A', color: '#FFFFFF' }}
    stripe="#F4F6FA"
    border="#5B6680"
  />
</Pagina>
```

A 1ª coluna fica com 40%; as outras dividem o resto pelo conteúdo. Números como string para manter a vírgula e o sinal; a cor do texto vem do Slide. Mais de ~10 linhas num 16:9: `paginate` (6.19) ou divida em dois slides.

### 6.10 Esconder ou trocar por breakpoint

```tsx
<Text fontSize={12} color="#5B6680" display={{ base: 'none', tall: 'flex' }}>Nota que só cabe em 4:3.</Text>
<Box display={{ base: 'flex', tall: 'none' }} gap={12}>…versão lado a lado…</Box>
```

`display="none"` tira o nó do layout e do PPTX naquele tamanho; os irmãos mantêm o índice no path. Para mudar quantos itens aparecem, `items.slice(0, ctx.pick({ base: 3, tall: 5 }))`.

### 6.11 Fluxograma

Nós num **grid** (não absolutos: o grid se adapta a 4:3), cada um com `id`; conectores depois.

```tsx
const Step = ({ id, shape, color, children }: { id: string; shape: 'pill' | 'roundRect' | 'diamond' | 'parallelogram'; color: string; children: string }) => (
  <Box id={id} shape={shape} width={shape === 'diamond' ? 120 : 130} height={shape === 'diamond' ? 80 : 46} backgroundColor={color}
    justifyContent="center" alignItems="center" padding={shape === 'parallelogram' ? '0 20' : '0 8'}>
    <Text fontSize={12} color="#FFFFFF" textAlign="center">{children}</Text>
  </Box>
);

<Slide padding="24 32" gap={16}>
  <Text fontSize={24} fontWeight="bold">Como um pedido é atendido</Text>
  <Box display="grid" gridTemplateColumns="repeat(4, 1fr)" gridTemplateRows="1fr 1fr" placeItems="center" flex={1}>
    <Step id="inicio" shape="pill" color="#1B2A4A">Pedido chega</Step>
    <Step id="validar" shape="roundRect" color="#2F6FED">Validar</Step>
    <Step id="ok" shape="diamond" color="#F59E0B">Estoque?</Step>
    <Step id="enviar" shape="roundRect" color="#10B981">Enviar</Step>
    <Box gridColumn={3} gridRow={2}><Step id="comprar" shape="parallelogram" color="#EF4444">Comprar</Step></Box>
  </Box>
  <Connector from="inicio" to="validar" />
  <Connector from="validar" to="ok" />
  <Connector from="ok" to="enviar" label="sim" labelStyle={{ background: '#FFFFFF' }} />
  <Connector from="ok" to="comprar" label="não" labelStyle={{ background: '#FFFFFF' }} />
  <Connector from="comprar" to="enviar" fromSide="right" toSide="bottom" route="elbow" />
</Slide>
```

Rótulo com `background` igual ao fundo do slide "corta" a linha atrás do texto. Exemplo maior: `examples/diagrams/fluxo.tsx`.

### 6.12 Arquitetura com ícones

```tsx
const Card = ({ id, icon, title }: { id: string; icon: string; title: string }) => (
  <Box id={id} display="flex" alignItems="center" gap={8} padding="8 12" backgroundColor="#FFFFFF" border="1px solid #CBD5E1" borderRadius={6}>
    <Icon src={`../assets/icons/${icon}.svg`} size={20} color="#2F6FED" flexShrink={0} />
    <Text fontSize={12} fontWeight="bold">{title}</Text>
  </Box>
);

<Slide padding="24 32" gap={16} backgroundColor="#F8FAFC">
  <Text fontSize={24} fontWeight="bold">Arquitetura</Text>
  <Box display="grid" gridTemplateColumns="1fr 1fr" columnGap={60} alignItems="center" flex={1}>
    <Box border="1.5px dashed #2F6FED" borderRadius={10} padding={12} gap={10}>
      <Text fontSize={11} fontWeight="bold" color="#2F6FED">CLIENTES</Text>
      <Card id="web" icon="globe" title="Site" />
      <Card id="app" icon="user" title="App" />
    </Box>
    <Box border="1.5px dashed #10B981" borderRadius={10} padding={12} gap={10}>
      <Text fontSize={11} fontWeight="bold" color="#10B981">BACKEND</Text>
      <Card id="api" icon="server" title="API" />
      <Card id="db" icon="database" title="Banco" />
    </Box>
  </Box>
  <Connector from="web" to="api" route="elbow" />
  <Connector from="app" to="api" route="elbow" />
  <Connector from="api" to="db" />
</Slide>
```

Agrupamento = Box com `border="… dashed …"`. `columnGap` largo deixa espaço para a dobra do cotovelo.

### 6.13 Linha do tempo com setas

```tsx
const STEPS = [
  { id: 'q1', label: 'Q1', text: 'Piloto em 2 lojas' },
  { id: 'q2', label: 'Q2', text: 'Rede sul' },
  { id: 'q3', label: 'Q3', text: 'Rede nacional' },
  { id: 'q4', label: 'Q4', text: 'App próprio' },
];

<Box display="flex" justifyContent="space-between" alignItems="flex-start">
  {STEPS.map((step) => (
    <Box alignItems="center" gap={8} width={130}>
      <Box id={step.id} shape="ellipse" width={48} height={48} backgroundColor="#2F6FED" justifyContent="center" alignItems="center">
        <Text fontSize={14} fontWeight="bold" color="#FFFFFF">{step.label}</Text>
      </Box>
      <Text fontSize={13} textAlign="center">{step.text}</Text>
    </Box>
  ))}
</Box>
{STEPS.slice(1).map((step, index) => <Connector from={STEPS[index]!.id} to={step.id} strokeWidth={2} stroke="#94A3B8" />)}
```

Seta solta sem nós: `<Shape kind="line" width={80} height={0} strokeWidth={2} endArrow="triangle" />`, `<Shape kind="arrowRight" width={40} height={20} />` (seta cheia) ou um `Path` (`d="M0 12 L16 12 M10 6 L16 12 L10 18"` com `lineCap="round"`). As três receitas estão em `examples/diagrams/receitas.tsx`.

### 6.14 Relatório corrido com rodapé numerado

```tsx
<Deck footer={RODAPE /* §4 "Número de slide e rodapé" */}>
  <Slide padding="32 40 40" gap={12}>
    <Text fontSize={24} fontWeight="bold">O ano em resumo</Text>
    <Text paginate flex={1} fontSize={16} lineHeight={1.4}>{textoLongo}</Text>
  </Slide>
</Deck>
```

O texto que não cabe continua nos slides seguintes, com o mesmo título e o rodapé numerado (`1 / 4`, `2 / 4`…). Parágrafos separados por `'\n'`.

### 6.15 Nota de rodapé

```tsx
<Text fontSize={18}>Receita recorde<Sup href="slide:3">1</Sup> no trimestre.</Text>
…
<Text fontSize={11} color="#64748B"><Sup>1</Sup> Fonte: balanço auditado de 2026.</Text>
```

`href="slide:3"` no número leva ao slide de notas (3 = o 3º `<Slide>` do seu Deck).

### 6.16 Índice com links

```tsx
const SECOES = [{ titulo: 'O ano em resumo', slide: 2 }, { titulo: 'Notas', slide: 3 }];

<Box gap={10}>
  {SECOES.map((s) => <Text fontSize={20} href={`slide:${s.slide}`} color="#2F6FED">{s.titulo}</Text>)}
</Box>
```

### 6.17 Dashboard: empilhado + tabela colorida por valor

```tsx
import type { TableCellContext, TableCellSpec } from 'pptsx';

const delta = ({ col, value, header }: TableCellContext): Partial<TableCellSpec> | undefined => {
  if (header || col !== 3 || typeof value !== 'number') return undefined;
  const text = `${value > 0 ? '+' : ''}${value.toFixed(1).replace('.', ',')}%`;
  return value < 0 ? { text, color: '#B91C1C', fill: '#FEE2E2', fontWeight: 'bold' } : { text, color: '#047857' };
};

<Slide padding="28 36" gap={14} color="#1B2A4A">
  <Text fontSize={24} fontWeight="bold">Vendas por canal</Text>
  <Box display="grid" gridTemplateColumns={{ base: 'repeat(2, minmax(0, 1fr))', tall: '1fr' }} gap={20} flex={1}>
    <Chart kind="stackedBar" legend={{ position: 'top' }} yAxis={{ title: 'R$ mi' }} labels={{ position: 'center' }}
      data={{ categories: ['T1', 'T2', 'T3', 'T4'], series: [
        { name: 'Varejo', values: [18, 20, 22, 26] }, { name: 'Online', values: [6, 8, 9, 12] }] }} />
    <Table fontSize={13} header={{ fill: '#1B2A4A', color: '#FFFFFF' }} border="#CBD5E1" valign="middle" cell={delta}
      columns={[{ header: 'Canal' }, { header: '2025', align: 'right' }, { header: '2026', align: 'right' }, { header: 'Δ', align: 'right' }]}
      rows={[['Varejo', '80,0', '86,0', 7.5], ['Online', '38,0', '35,0', -7.9]]} />
  </Box>
</Slide>
```

O Δ entra como **número** (o `cell()` decide cor e formato pelo valor) e sai como texto com vírgula.

### 6.18 Dispersão com duas séries; tabela com cabeçalho duplo

```tsx
<Chart kind="scatter" flex={1} xAxis={{ title: 'área (m²)', min: 100 }} yAxis={{ title: 'receita (R$ mi)' }}
  data={{ series: [
    { name: 'Rua', points: [[120, 3.1], [180, 4.0], [240, 4.6], [300, 5.8]] },
    { name: 'Shopping', points: [[150, 4.2], [210, 5.1], [270, 6.4]] }] }} />

<Table fontSize={13} header={{ fill: '#1B2A4A', color: '#FFFFFF' }} border="#CBD5E1" stripe="#F4F6FA"
  headerRows={[[{ text: 'Região', rowSpan: 2, valign: 'middle' }, { text: '2025', colSpan: 2, align: 'center' }, { text: '2026', colSpan: 2, align: 'center' }]]}
  columns={[{ header: '', width: '28%' }, { header: 'R$ mi', align: 'right' }, { header: 'part.', align: 'right' }, { header: 'R$ mi', align: 'right' }, { header: 'part.', align: 'right' }]}
  rows={[['Sudeste', '88,4', '42%', '96,1', '43%'], ['Sul', '42,1', '20%', '44,8', '20%'],
         [{ children: <B>Total</B> }, { children: <B>210,4</B> }, '100%', { children: <B>224,1</B> }, '100%']]} />
```

Para uma linha de tendência no scatter, passe-a como outra série de pontos (os dois extremos da reta).

### 6.19 Tabela longa → `paginate`

```tsx
<Slide padding="28 36 32" gap={12}>
  <Text fontSize={24} fontWeight="bold">Lançamentos do período</Text>
  <Table paginate flex={1} fontSize={12} header={{ fill: '#1B2A4A', color: '#FFFFFF' }} stripe="#F4F6FA" border="#CBD5E1"
    columns={[{ header: 'Data', width: '12%' }, { header: 'Descrição' }, { header: 'Valor (R$)', align: 'right', width: '16%' }]}
    rows={lancamentos} />
</Slide>
```

40 linhas viram 4 slides em 16:9 (12/12/12/4) e 3 em 4:3, com título e cabeçalho repetidos; o `slide-continued` diz as linhas por parte.

### 6.20 Deck a partir de dados (CSV ao lado do deck)

O deck é uma função pura sobre os dados: troque o arquivo e rode o build de novo. O caminho é relativo ao arquivo do deck, de qualquer pasta de onde o comando rode.

```tsx
import { readdirSync } from 'node:fs';
import { readCsv } from 'pptsx';

// O CSV mais recente de dados/ (vendas-AAAA-MM.csv), uma linha por objeto; numbers: true converte os números.
const arquivo = readdirSync('./dados').filter((n) => n.endsWith('.csv')).sort().at(-1)!;
const vendas = readCsv(`./dados/${arquivo}`, { numbers: true });
const total = vendas.reduce((soma, v) => soma + Number(v.receita), 0);

<Slide padding={40} gap={12}>
  <Text fontSize={16} color="#52606D">Receita do mês</Text>
  <Text fontSize={60} fontWeight="bold">R$ {(Math.round(total / 1e5) / 10).toLocaleString('pt-BR')} mi</Text>
  <Chart kind="bar" data={{ categories: vendas.map((v) => v.regiao), series: [{ name: 'Receita', values: vendas.map((v) => Number(v.receita)) }] }} labels flex={1} />
</Slide>
```

- `readCsv(caminho, { separator?, numbers?, decimal? })` (de `pptsx`): aspas, `""`, quebra de linha dentro do campo e o `;` do Excel em português (detectado quando o cabeçalho só tem ele). Sem opções, os valores vêm em texto (célula vazia = `''`). Com `numbers: true`, os números viram número e a **célula vazia vira `null`** (o dado que falta: no gráfico, a lacuna); com `;`, o decimal é a vírgula (`"1.234,5"` → 1234.5), ou o que `decimal` disser. `readJson(caminho)` lê um JSON. Os dois leem ao lado de quem chama (o deck ou o módulo do DS).
- Sem `numbers`, `Number('')` dá 0: se a célula vazia é "sem dado" (e não zero), passe `null`, e o gráfico deixa a lacuna. Um texto que não é número dá `NaN`, e o `check` aponta o ponto (`data.series[0].values[3]`).
- **Formatar número:** o `toLocaleString` do motor ignora as opções; use `formatNumber(valor, '#,##0.0', ctx.lang)` (de `pptsx`): o formato é o do Excel e o idioma troca os separadores (`1234.5` → `"1.234,5"` em pt-BR, `"1,234.5"` em en-US; `'0%'` para porcentagem).
- **Um deck por segmento** (região, cliente): o deck lê `ctx.params` e a CLI faz um por valor. `pptsx-rs build deck.tsx --param regiao=Sul` → `ctx.params.regiao === 'Sul'`; `--each regiao=Sul,Norte,Centro-Oeste` grava `dist/Sul/deck-Sul.16x9.pptx` (e `.pdf` com `--pdf`), `dist/Norte/deck-Norte…`: o nome do arquivo leva o valor, para o anexo dizer de quem é. O idioma chega em `ctx.lang` (`--lang en-US` ou `lang` da config): um layout, o texto por idioma. **Região × idioma num comando só:** repita o `--each`, e `lang` é a chave do idioma: `--each regiao=Sul,Sudeste --each lang=pt-BR,en-US` faz as quatro combinações (`dist/Sul-en-US/deck-Sul-en-US.16x9.pdf`…). `--name` troca o nome base dos arquivos.

```tsx
export default defineDeck((ctx) => {
  const linhas = vendas.filter((v) => !ctx.params.regiao || v.regiao === ctx.params.regiao);
  return <Deck>{/* … */}</Deck>;
});
```

### 6.21 Gráfico com a marca: linha grossa, um ponto em destaque, rótulos escolhidos

`lineWidth` (pt), `pointColors` (uma cor por ponto, `null` = a da série; na barra pinta a barra, na linha põe um marcador) e `labelPoints` (índices; `-1` é o último) são da **série**; saem no gráfico nativo (editável) e na prévia.

```tsx recipe
<Slide padding={40} gap={8} backgroundColor="#F4F1EA">
  <Text fontSize={13} fontWeight="bold" letterSpacing={2} color="#6B6670">SEGUIDORES, EM MIL</Text>
  <Chart kind="line" flex={1} colors={['#16141A']} yAxis={{ grid: false, hidden: true }}
    data={{ categories: ['jan', 'fev', 'mar', 'abr', 'mai', 'jun'],
            series: [{ name: 'Seguidores', values: [18, 24, 31, 39, 50, 61], lineWidth: 4,
                       pointColors: [null, null, null, null, null, '#FF4D2E'], labelPoints: [0, -1] }] }} />
</Slide>
```

### 6.22 Régua proporcional (cronograma em semanas)

Uma coluna por semana e cada fase com `gridColumn="início / span semanas"`: os blocos ficam proporcionais à duração, em qualquer tamanho. Se o Box da régua tiver `flex={1}` (altura sobrando), as linhas `auto` esticam para dividir a sobra (`alignContent` é `stretch`, como no CSS): ponha `alignContent="start"`.

```tsx recipe
<Slide padding={40} gap={12}>
  <Text fontSize={28} fontWeight="bold">10 semanas, 4 fases</Text>
  <Box display="grid" gridTemplateColumns="repeat(10, minmax(0, 1fr))" columnGap={4} rowGap={6}>
    {[1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((s) => <Text key={s} gridRow={1} fontSize={10} color="#6B6670">{s}</Text>)}
    {[['Imersão', 1, 2, '#16141A', '#FFFFFF'], ['Estratégia', 3, 3, '#16141A', '#FFFFFF'], ['Criação', 6, 3, '#FF4D2E', '#16141A'], ['Entrega', 9, 2, '#16141A', '#FFFFFF']].map(([fase, inicio, semanas, fundo, tinta]) => (
      <Text key={fase} gridRow={2} gridColumn={`${inicio} / span ${semanas}`} backgroundColor={fundo} color={tinta} fontSize={13} fontWeight="bold" padding="8 10">{fase}</Text>
    ))}
  </Box>
</Slide>
```

### 6.23 Número grande com unidade pequena

O número com tracking fechado e a unidade em `Span` com o próprio `letterSpacing` (sem ele, herda o do número e fica espremida); os trechos de um Text dividem a linha de base.

```tsx recipe
<Slide padding={40} gap={4}>
  <Text fontSize={13} letterSpacing={2} color="#6B6670">INVESTIMENTO</Text>
  <Text fontSize={120} fontWeight={300} letterSpacing={-4} lineHeight={1}>
    <Span fontSize={32} letterSpacing={0}>R$ </Span>380<Span fontSize={32} letterSpacing={0}> mil</Span>
  </Text>
</Slide>
```

### 6.24 Conteúdo colado no fundo, fios alinhados entre colunas

Num grid de linhas compartilhadas (número, título com fio, descrição), os fios ficam na mesma altura mesmo com descrições de tamanhos diferentes, e a 1ª linha `minmax(0, 1fr)` empurra tudo para baixo. Resolve também o `justifyContent="space-between"` que desalinha cartões de alturas diferentes.

```tsx recipe
<Slide padding={40} gap={16}>
  <Text fontSize={28} fontWeight="bold">O que fazemos</Text>
  <Box flex={1} display="grid" gridTemplateColumns="repeat(3, minmax(0, 1fr))" gridTemplateRows="minmax(0, 1fr) auto auto" columnGap={24}>
    {[['01', 'Estratégia', 'Território e posicionamento antes de qualquer peça.'], ['02', 'Identidade', 'Nome, símbolo e sistema visual.'], ['03', 'Conteúdo', 'Linha editorial com voz própria, sem fórmula e sem pressa.']].map(([n, titulo, texto], i) => [
      <Text key={`n${i}`} gridColumn={i + 1} gridRow={1} alignSelf="end" fontSize={48} fontWeight={300}>{n}</Text>,
      <Text key={`t${i}`} gridColumn={i + 1} gridRow={2} borderTop="1px solid #D9D2C3" paddingTop={8} fontSize={18} fontWeight="bold">{titulo}</Text>,
      <Text key={`d${i}`} gridColumn={i + 1} gridRow={3} fontSize={14} color="#6B6670">{texto}</Text>,
    ])}
  </Box>
</Slide>
```

### 6.25 Cronograma (Gantt) em `Table`

As semanas como colunas e a célula pintada (`fill`) onde a frente está ativa: editável no PowerPoint como tabela.

```tsx recipe
<Slide padding={40} gap={12}>
  <Text fontSize={28} fontWeight="bold">Cronograma</Text>
  <Table fontSize={12}
    columns={[{ header: 'Frente', width: 140 }, ...['S1', 'S2', 'S3', 'S4', 'S5', 'S6', 'S7', 'S8'].map((s) => ({ header: s, align: 'center' }))]}
    rows={[['Pesquisa', 1, 3], ['Identidade', 3, 6], ['Lançamento', 6, 8]].map(([frente, de, ate]) =>
      [frente, ...[1, 2, 3, 4, 5, 6, 7, 8].map((s) => (s >= de && s <= ate ? { text: '', fill: '#FF4D2E' } : ''))])} />
</Slide>
```

### 6.26 Cartão que muda de estrutura no 4:3

O mesmo cartão em coluna no 16:9 (três lado a lado) e em linha no 4:3 (um embaixo do outro), só com props responsivas.

```tsx recipe
<Slide padding={40} gap={16}>
  <Text fontSize={28} fontWeight="bold">Resultados</Text>
  <Box display="grid" gridTemplateColumns={{ base: 'repeat(3, minmax(0, 1fr))', tall: 'minmax(0, 1fr)' }} gap={12} flex={1}>
    {[['+212%', 'de engajamento em seis meses'], ['61 mil', 'seguidores no fim do projeto'], ['4,8', 'de nota média nas avaliações']].map(([valor, rotulo]) => (
      <Box key={valor} backgroundColor="#F4F1EA" padding={16} display="flex" flexDirection={{ base: 'column', tall: 'row' }} alignItems={{ base: 'flex-start', tall: 'center' }} gap={{ base: 4, tall: 16 }}>
        <Text fontSize={{ base: 40, tall: 32 }} fontWeight="bold" flexShrink={0}>{valor}</Text>
        <Text fontSize={14} color="#6B6670">{rotulo}</Text>
      </Box>
    ))}
  </Box>
</Slide>
```

## 7. CLI e fluxo de trabalho

**Caminho preferido, se o servidor MCP do pptsx estiver conectado** (é o próprio binário: `pptsx-rs mcp`, com `--ds <caminho|pacote>` para registrar um DS): use as ferramentas em vez do shell — `diagnose({ deck })` para iterar (rápido, sem PNG), `preview({ deck, size, slide, params? })` para ver um slide, `build({ deck, sizes, pdf?, params? })` no fim (grava o .pptx e devolve o overview), `lint({ deck })`, `guide({ section: "§8" })` e `schema({ primitive: "text" })` para consultar. `isError: true` quer dizer que o deck tem diagnóstico `error` (a ferramenta funcionou). Sem o MCP, a CLI abaixo faz o mesmo.

**Pasta nova:** `pptsx-rs init <pasta>` cria `deck.tsx` de exemplo (com o `@pptsx/ds`, o design system do binário; `--no-ds` para um deck só de primitivas), `tsconfig.json`, `pptsx.config.ts`, `assets/`, `.gitignore`, `package.json` (só `"type": "module"`, para o editor tratar o deck como módulo ES; nada de `npm install`) e os tipos para o editor em `.pptsx/types/` (de `pptsx`, de `@pptsx/ds` e de `@pptsx/ds-kit`: o editor confere o deck sem `npm install`). Com `--ds <caminho|pacote>`, o deck já importa os componentes do DS e a config o registra. Num projeto que já existe, `pptsx-rs types <pasta>` grava só os tipos. Imports `from 'pptsx'`; imagens relativas ao deck (`'./assets/foto.png'`). Tokens, layouts e componentes **não** vêm no núcleo: use o `@pptsx/ds`, um design system próprio (§5) ou primitivas.

```
pptsx-rs check deck.tsx --size 16x9,4x3 --json     # só os diagnósticos, sem gravar nada: o ciclo de correção
pptsx-rs build deck.tsx --size 16x9,4x3            # .pptx, PNGs e diagnostics.json em dist/
pptsx-rs lint  deck.tsx                            # regras da engine e as do DS da config
```

| comando | o que faz |
|---|---|
| `build <deck.tsx>` | grava os arquivos abaixo. Flags: `--size`, `--out` (padrão `dist/`), `--preview native\|none` e `--preview-width 1280` (os PNGs; maior para ler detalhe), `--only 3` ou `2,5-7` (PNG só desses slides, sem overview; o `.pptx` sai inteiro), `--pdf` (`<deck>.<tamanho>.pdf` ao lado), `--param chave=valor` e `--each chave=a,b` (§6.20), `--lang pt-BR` (também `ctx.lang`), `--line-breaks forced\|auto` (padrão `forced`: cada linha medida vira quebra manual, igual ao PNG), `--embed-fonts`, `--watch` (refaz a cada mudança salva no deck, na config, num módulo, num dado lido ou numa imagem), `--serve [--port 4173]` (preview ao vivo no navegador) |
| `check <deck.tsx>` | avalia e mede sem gravar; `--json` põe **só** a lista de diagnósticos no stdout; `--debug` imprime o frame (em pt) de cada nó |
| `lint <deck.tsx>` | riscos antes do build (`legacy-prop`, `keynote-line-height`, `grid-fr`, `slide-display-flex`, `off-theme-color`, `structure`), leitura e espaço (`text-small` com `target`, `slide-sparse`, `chart-cramped`), `font-not-embedded`, e as regras dos DS da config; `--json` |
| `init [pasta]`, `types [pasta]` | a pasta do deck e os tipos do editor (acima) |
| `skill`, `mcp` | a skill para agentes e o servidor MCP (§5 e o topo desta seção). `--ds` aceita a pasta do DS ou o arquivo de entrada (a raiz é a pasta com `package.json`, `starter.tsx` ou `skill/`). `skill --verify` roda `init` + `build` com o binário da skill numa pasta limpa; `--force` recria a pasta (só uma pasta de skill); `--bins <pasta>` leva os binários de outros sistemas (as pastas da release) com lançadores `bin/pptsx` e `bin\\pptsx.cmd`; `{{ds-dir}}` no `skill/SKILL.md` e no `starter.tsx` é a pasta da entrada do DS |
| `limits --ds <DS>` | quantos caracteres cabem em cada prop de texto dos componentes do DS, por tamanho (§5) |

`--size` aceita `16x9`, `16x10`, `4x3`, `wide` ou `10x7.5in`, separados por vírgula; sem ele vale `sizes` da config, senão o do DS registrado, senão `16x9`. `16x9` e `wide` têm a mesma proporção em escalas diferentes (720 × 405 e 960 × 540 pt): um DS desenhado num deles estoura no outro. `--out` é relativo à pasta de onde o comando roda.

Arquivos gerados (`<deck>` = nome do arquivo sem extensão):

```
dist/
├── deck.16x9.pptx
├── deck.16x9.overview.png     ← grade com todos os slides + selos
├── deck.16x9/slide-01.png …   ← um PNG por slide
├── deck.4x3.pptx / .overview.png / deck.4x3/…
└── deck.diagnostics.json      ← todos os diagnósticos, todos os tamanhos
```

- `check --json` põe no stdout **só** a lista de diagnósticos (`[]` = limpo); o progresso vai para o stderr. Se o deck nem rodar (erro de sintaxe, componente que não existe, prop com valor inválido, texto fora de `<Text>`…), a lista tem **um** diagnóstico `error` no slide 0: `deck-error` (com `data.file`, `data.line`, `data.column`), `structure` ou `legacy-prop` (com o `path` do nó). A mesma mensagem sai no stderr e o código de saída é 1. O `lint --json` devolve o mesmo achado em `findings`. A avaliação para no primeiro erro: corrija e rode de novo.
- **Exit code**: `1` se houver qualquer diagnóstico `error` ou falha, inclusive um arquivo de saída que não pôde ser gravado (a mensagem no stderr diz qual); `0` caso contrário. `warning`/`info` não falham. No `lint`, `warning` também sai 1 (é um risco a tratar); só `info` sai 0.
- Sempre gere **os dois tamanhos** (`16x9,4x3`, ou os do DS); inclua `wide` se o deck usa esse breakpoint.
- **PDF:** `build --pdf` grava `<deck>.<tamanho>.pdf`, uma página vetorial por slide visível (o oculto fica de fora), do mesmo desenho do PNG. O texto vai como contorno: nítido em qualquer zoom e sem fonte faltando no leitor, mas **não selecionável** (para texto selecionável, exporte o `.pptx` pelo PowerPoint ou Keynote).
- **Ver um slide rápido:** `build deck.tsx --only 3 --preview-width 2400` gera só o PNG do slide 3, grande; o número é o do arquivo gerado (o do overview).
- **O time vai editar no PowerPoint:** `editable: true` na config (ou no `createDs`) liga `lineBreaks: 'auto'` (o texto reflui ao editar, sem uma quebra manual por linha medida; a caixa continua do tamanho calculado, sem o "ajustar texto" automático do PowerPoint) e `embedFonts` (as faces da marca que o deck usa vão no arquivo); o lint avisa (`font-not-embedded`) quando a fonte da marca não vai. O arquivo tem um layout só, a não ser que o deck use `defineLayout` (§5): "Novo slide" no PowerPoint sai sem a marca.
- Config opcional `pptsx.config.ts` (`defineConfig({ fonts?, sizes?, lang?, textSafety?, lineBreaks?, embedFonts?, editable?, target?, theme?, document? })`), lida da pasta do deck (ou da mais próxima acima dela); flags vencem a config.
- **`textSafety`** (padrão `0.97`): o texto quebra em 97% da largura da área, uma folga para a diferença de renderização entre PowerPoint, Keynote e o preview. Um título medido "no limite" quebra antes do que o PNG parece permitir: ao escrever os limites de um DS, meça com o `check` e não pelo olho.

## 8. Diagnósticos

Formato (cada item de `diagnostics.json` e da lista do `check --json`):

```json
{
  "size": "16x9",
  "slide": 2,
  "severity": "error",
  "code": "text-overflow",
  "path": "Slide > Box > Text",
  "message": "Texto estourou 0.5% (1.2 pt) da altura disponível mesmo em 19 pt (mínimo); reduza o conteúdo, aumente a área ou baixe minSize.",
  "data": { "overflowPt": 1.2, "overflowPct": 0.5, "fromSize": 20, "toSize": 19 }
}
```

`slide` começa em 1 e é o índice no **arquivo gerado**; com paginação, os slides seguintes andam e o diagnóstico traz `data.sourceSlide` = índice no `<Deck>` do autor. `severity`: `error` (corrigir), `warning` (aceitável se intencional), `info` (só aviso).

Campos de `data` (opcionais): `overflowPt`/`overflowPct`, `fromSize`/`toSize`, `axis` (`"width"` num `nowrap`), `shownRows`/`totalRows` (`table-overflow`) e:

- `causedBy`: path do nó que **provocou** este estouro (um irmão que pede mais espaço do que há). Corrija a causa primeiro; os derivados somem sozinhos. Dentro de grid não há `causedBy` entre células: cada célula é dona do próprio estouro.
- `count` e `paths`: diagnóstico **agrupado**. Irmãos homônimos com o mesmo problema viram um item só (`Box[0..7]`, `Box[0,2,5]`). Corrija uma vez, no `.map` ou componente.
- `component`: o componente do autor **com as props** dentro do qual está o nó, `<Risks items=[4 itens] status="warn" />` (o resumo imprime `no componente <…>`). É ali que se mexe: menos itens, texto mais curto, outra prop; o `path` abaixo dele é o interior do componente (do design system), não o seu código.

### Como ler o `path`

- Segmentos separados por ` > `, do slide até o nó. Segmento = primitiva (`Slide`, `Box`, `Text`…) **ou o nome do componente** que devolveu o nó (`Pagina`, `Lista`, o `Card` de um design system).
- `[i]` aparece quando o pai tem mais de um filho com o mesmo segmento (índice entre esses irmãos, a partir de 0). Um nó com `display="none"` some, mas conta no índice.
- Exemplo: `Pagina > Box > Lista > Box[2] > Text` = corpo da `Pagina`, terceiro item da `Lista`.

### Códigos

| code | severity | causa | correção típica |
|---|---|---|---|
| `text-shrunk` | info | o texto (ou a tabela inteira) foi reduzido e coube | nada; se ficou pequeno, encurte ou dê área |
| `deck-error` | error | o deck não avaliou: erro de sintaxe, nome não definido, import que não existe, algo fora do subconjunto de JS (slide 0; `data.file`, `data.line`, `data.column`) | corrija a linha apontada e rode de novo (um erro por vez) |
| `structure` | error | prop com valor inválido (`color="azul"`, `<Chart kind="pizza">`, `<Chart>` sem `kind` ou sem `data`), texto fora de `<Text>`, filho no lugar errado (slide 0, com o `path`) | a mensagem diz o valor aceito |
| `contrast-low` | warning / info | o texto e a cor pintada atrás dele (a caixa, a forma que o contém, o fundo do slide ou o `light1` do tema) ficam abaixo do WCAG AA: 4,5:1 no texto comum, 3:1 no grande (18 pt, ou 14 pt em negrito). Abaixo de 3:1 é **warning** (custa ler); entre 3:1 e 4,5:1 num texto comum, **info**. `data`: `ratio`, `required`, `color`, `background`. Fundo de imagem ou degradê não é medido | escureça o texto ou clareie o fundo (ou o contrário); num tom da marca sobre branco, use-o em texto grande |
| `text-overflow` | error | `shrink` chegou em `minSize` e não cabe, `fit="error"` estourou, ou a área é 0 pt. `data.axis: "width"`: `nowrap` mais largo que a área | com `causedBy`: corrija a causa. Senão: encurte; dê área (`flex={1}` no contêiner, menos padding/gap/borda); baixe `minSize`; divida o slide; `fit="truncate"`. Numa célula de grid de altura fixa: track `auto` |
| `text-word-broken` | warning | palavra mais larga que a linha, partida por caractere (com `data.cause: "flex-basis-0"`: o `flex={0}` deu largura 0 ao texto numa linha) | abrevie ("R$ 52,4 mi"); dê largura; reduza o `fontSize` do valor. Tabela: `width` maior na coluna citada |
| `table-overflow` | error | a `Table` não cabe nem no `minSize`; `data.shownRows` de `data.totalRows` cabem | `paginate` na Table, menos linhas, texto mais curto, mais área |
| `table-cell-icon` | info | a tabela tem ícone em célula: o ícone sai como forma **sobre** a tabela (não acompanha se a tabela for movida no PowerPoint) | nada; se a tabela vai ser editada, tire o ícone |
| `text-illegible` | warning | o shrink desceu abaixo de 10 pt (só com `minSize` < 10) | encurte ou dê área |
| `text-truncated` | warning | `truncate`/`maxLines` cortou com `…` | se não era a intenção: encurte ou aumente a área |
| `box-overflow` | error | filhos em fluxo (tamanhos fixos, margens, gap, padding, borda) somam mais que a área de conteúdo; linhas do wrap que não cabem; item maior que a sua **célula de grid** | reduza fixos/gap/margens; `flexShrink` volta a 1; troque fixos por `flex`/`%`; no grid, track `auto` ou `minmax(auto, …)`; no wrap, dê altura ou menos itens |
| `out-of-slide` | error | nó **em fluxo** fora do slide | reduza; use `%`/`flex`; decoração → `position="absolute"` |
| `module-warning` | warning | um módulo do deck ou do design system chamou `console.warn`/`console.error` durante o build (um ícone com nome desconhecido que caiu num padrão, por exemplo); slide 0, sem path | faça o que a mensagem diz (corrija o nome, a prop); o aviso vem do código, não do layout |
| `css-not-emitted` | warning | propriedade CSS sem de/para no PPTX (`overflow: hidden`, `conic-gradient`, `filter`, `scale`/`skew`, sombra `inset`/`spread`/múltipla, sombra sem fundo, raio por canto, raio com bordas diferentes por lado, track fora do subconjunto, rotate em Chart/Table, propriedade desconhecida). Nome parecido com uma prop que existe (`fontsize`, `font-size`, `colour`, `bg`): a mensagem pergunta "Você quis dizer `fontSize`?" e `data.suggestion` traz o nome certo. O preview também não desenha | remova ou troque por uma suportada (§3); se o efeito é dispensável, ignore |
| `slide-continued` | info | um `Box paginate` (itens), `Text paginate` (`data.kind: "text"`, linhas) ou `Table paginate` (`data.kind: "table"`, linhas da tabela) virou `data.parts` slides | nada; partes desequilibradas → `fontSize`/`gap` responsivos |
| `font-weight-fallback` | warning | `fontWeight` sem face registrada a até 100; `data.requestedWeight` / `data.usedWeight` | registre a face desse peso em `fonts` ou use um peso que existe |
| `link-target-missing` | error | `href="slide:N"` com N maior que os slides do `<Deck>`; o link não sai | corrija o N (número do `<Slide>` no seu Deck, a partir de 1) |
| `image-upscaled` | info | imagem ampliada acima de 96 dpi | arquivo com mais resolução ou área menor |
| `glyph-missing` | info | caractere sem glifo na fonte do trecho (`✓`, `★` na Arial; a mensagem dá o código `U+…`): o preview mostra um quadrado e o PowerPoint troca por outra fonte, com outra largura | outro caractere, um `Icon`, ou uma fonte que o tenha |
| `image-missing` | warning | o arquivo de um `Image` (ou de um `backgroundImage: url(…)`) não existe ou não abre; a mensagem traz o caminho resolvido. O `Image` sai como um retângulo cinza; o fundo, não sai | corrija o caminho (relativo à pasta do deck) ou ponha o arquivo lá; se a imagem ainda vai chegar, o retângulo cinza serve de lugar |
| `font-missing` | error | família não registrada ou não achada; único diagnóstico desse Text | tire `fontFamily` (Arial), registre a face ou instale |
| `connector-target-missing` | error | `from`/`to` de um `Connector` sem nó com esse `id` no slide (a mensagem lista os ids do slide); o conector não sai | ponha `id` no nó certo ou corrija o nome |
| `placeholder-unused` | info | o layout declara um placeholder que nenhum nó do 1º slide dele marca (`data.layout`, `data.placeholders`); ele não sai no layout | marque um nó com `placeholder="…"`, tire o nome da lista ou marque-o como opcional (`'title?'`) |
| `connector-omitted` | info | com `paginate`, as duas pontas caíram em slides diferentes; o conector não sai | tire um dos nós do Box paginate ou encurte a lista |
| `icon-rasterized` | info | o SVG do `Icon` saiu como imagem (motivo na mensagem: gradiente, `transform`, `<defs>`, opacidade, texto…) ou `render="image"` | aceite, ou simplifique o SVG para só formas e cores sólidas |
| `path-invalid` | error | o `d` de um `Path` tem comando fora de `M L H V C S Q T A Z` ou número malformado; nada é desenhado | corrija o `d` (a mensagem diz o trecho) |
| `container-unsized` | warning | um `Container` recebeu largura ou altura 0: o pai depende do conteúdo, e o `Container` não dá tamanho pelo conteúdo | `flex={1}` (com altura no pai), `width`/`height`, ou uma célula de grid com tamanho |
| `container-depth` | error | `Container` aninhado além de 3 níveis; o de dentro ficou vazio | meça uma vez no nível de fora e passe `box` para baixo |
| `font-not-embeddable` | warning | com `--embed-fonts`: face não embutível (`.ttc`, `.otf` CFF, licença) | `.ttf` de uma face com licença de embed |

Só no `lint` (info): `font-not-embedded` (a fonte da config/DS não vai no arquivo; `embedFonts` ou `editable`), `text-small` (com `target`: corpo abaixo do mínimo do destino, um achado por tamanho com os slides), `slide-sparse` (conteúdo em menos de 10% do slide), `chart-cramped` (gráfico menor que ~200 × 120 pt num slide de 720 pt).

Mensagens reais:

```
✖ text-overflow em Slide > Text[0]
  Texto estourou 73.9% (10.7 pt) da altura disponível mesmo em 22 pt (mínimo); reduza o conteúdo, aumente a área ou baixe minSize. Esse estouro é consequência: Slide > Text[1] pede 131.9 pt a mais do que a área tem; corrija Slide > Text[1] primeiro.
✖ text-overflow em Slide > Box > Text[1]
  Texto estourou 34.2% (20.5 pt) da altura disponível em 14 pt (fit="error" não ajusta); reduza o conteúdo, aumente a área ou troque para fit="shrink" ou fit="truncate".
✖ box-overflow em Slide > Box > Box
  O item ocupa 212 × 98.6 pt (com margens), mas a célula do grid tem 212 × 60 pt: estouro de 38.6 pt (64.4%). Use um track auto/minmax(auto, …) nessa linha/coluna, reduza o conteúdo ou o tamanho fixo do item.
✖ box-overflow em Slide > Box
  As linhas do wrap ocupam 64.2 pt na vertical, mas a área de conteúdo tem 60 pt: estouro de 4.2 pt (7%). Reduza width/height fixos ou gap/padding, permita flexShrink nos filhos (flexShrink={0} impede), ou aumente o contêiner.
✖ box-overflow em Slide > Box[0]
  Os filhos em fluxo somam 120 pt na vertical (column), mas a área de conteúdo tem 100 pt: estouro de 20 pt (20%). Reduza width/height fixos ou gap/padding, permita flexShrink nos filhos (flexShrink={0} impede), ou aumente o contêiner.
▲ css-not-emitted em Slide > Box
  A propriedade CSS overflow: hidden não sai no PPTX: o PPTX não recorta formas; os filhos saem inteiros. O preview também não a desenha; remova-a ou troque por uma suportada (ver o guia: `pptsx-rs skill` ou a ferramenta guide do MCP).
• slide-continued em Pagina > Box > Lista
  Slide 1 do autor virou 3 slides (4 de 12 itens no 1º, 4 no 2º, 4 no 3º). Para caber em menos slides, reduza o fontSize dos itens ou o conteúdo.
• text-shrunk em Slide > Lista > Box[0..3] > Text
  Texto reduzido de 20 pt para 19 pt para caber na área. Se a redução incomodar, encurte o conteúdo ou aumente a área. (×4: mesmo problema em Box[0..3])
▲ text-word-broken em Pagina > Box > Box > Kpi[0,1,2,4] > Text[1]
  Palavra partida no meio por falta de largura: "52.400.000,00" não cabe inteira numa linha de 72 pt mesmo reduzido de 44 pt para 28 pt. Encurte a palavra/valor (abrevie, ex.: "R$ 52,4 mi"), alargue a área (menos colunas, flexGrow, width maior) ou reduza o fontSize.
✖ table-overflow em Pagina > Box > Box > Table
  Tabela estourou 41.5 pt (25.9%) da altura disponível mesmo em 10 pt (mínimo): 9 de 12 linhas cabem inteiras. Reduza linhas/colunas, encurte o texto das células, aumente a área ou baixe minSize.
✖ font-missing em Slide > Text
  Fonte "Inter regular" não foi encontrada: não está em `fonts` da config, ou foi registrada sem "file" e não existe no sistema. …
```

As mensagens usam os nomes CSS (`flexShrink`, `flexGrow`, `fontSize`); `minSize`, `nowrap` e `fit` são props da engine (§4).

O exit code não vem dentro do JSON: leia `$?` logo depois do comando (num pipe, ele é o do último programa).

Sem `--json`, a CLI imprime um resumo em que os derivados (com `causedBy`) aparecem **sob a causa**, com `↳`, e não contam no cabeçalho (`+N derivados`); o exit code conta todos.

Erros de estrutura (o deck não chega a ser medido; exit 1):

```
Texto "Olá" fora de <Text>; envolva o conteúdo em <Text> (em Slide > Box)
<Text> só aceita strings, números e <Span>/<B>/<I> como filhos (em Slide > Text)
<Span> só pode aparecer dentro de <Text> (em Slide > Box)
<Chart> precisa de width, height ou grow: um gráfico não tem tamanho próprio (em Slide > Chart)
<Chart>: a série "Receita" tem 3 valores para 4 categorias
<Table>: a linha 3 tem 3 células para 4 colunas
id "a" repetido no slide (já usado em Slide > Box); ids têm que ser únicos por slide (em Slide > Text)
<Shape kind="rect">: startArrow/endArrow só valem em kind="line"; para seta cheia use kind="arrowRight" ou <Connector>
<Connector> não aceita "backgroundColor": ele não é uma caixa (use from, to, fromSide, …)
<Icon>: não consegui ler "./icones/x.svg" (…)
Prop "href" de <Text>: … use "slide:N" com N ≥ 1 (o número do slide no seu <Deck>)
Só um nó paginate (<Box paginate> ou <Text paginate>) por slide; encontrados 2
<Text paginate> não combina com maxLines: o texto continua no próximo slide em vez de ser cortado
```

### O overview PNG

`<deck>.<size>.overview.png`: miniaturas numeradas (o número = `slide`). **Selo vermelho** = o slide tem `error`; **amarelo** = `warning`; sem selo = ok (ou só `info`). Use o overview para conferir visualmente (texto pequeno, área vazia, decoração por cima do texto) e `diagnostics.json` para saber o quê e onde.

### Checklist de correção

1. Rode `pptsx-rs check deck.tsx --size 16x9,4x3 --json` (mais `wide` se usar esse breakpoint) e leia o exit code.
2. Sem JSON e com uma mensagem no stderr: erro de estrutura/sintaxe; a mensagem traz o path ou `arquivo:linha:coluna`. Corrija e rode de novo.
3. Filtre `severity: "error"` e, entre eles, primeiro os **sem `causedBy`**: são as causas.
4. Para cada causa: ache o slide (`data.sourceSlide` se houver), siga o `path` no código. Agrupado (`count`, `[a..b]`): corrija uma vez, no `.map`/componente.
5. Aplique a correção que a `message` sugere. Prefira mudar estrutura (`flex`, grid, menos texto, empilhar em `tall`, `paginate`) a números mágicos.
6. Repita até **exit 0**; então `pptsx-rs build` e veja o overview do tamanho afetado.
7. O PNG mostrou algo que o diagnóstico não pega (área vazia, texto pequeno demais)? Ajuste e volte ao 1. Depois revise `warning` (`css-not-emitted`, palavra partida, truncamento) e `info`.

## 9. Armadilhas comuns

```jsx
// ERRADO: texto solto fora de <Text>  → erro "fora de <Text>"
<Box>Olá</Box>
// ERRADO: Text dentro de <Text>      → erro "só aceita strings, números e <Span>/<B>/<I>"
<Text>Receita <Text fontWeight="bold">subiu</Text></Text>
// CERTO:
<Text>Receita <B>subiu</B></Text>
```

- **Texto sempre dentro de `<Text>`**; o TypeScript não acusa outro elemento dentro de `<Text>`, o erro só aparece no build.
- **`display="flex"` é row**: um `Box` sem `display` empilha; com `display="flex"` os filhos ficam lado a lado. Para coluna explícita: `flexDirection="column"`.
- **Decoração absoluta sem `zIndex={-1}` pinta por cima** do conteúdo (regra do browser). Toda elipse/forma de fundo leva `zIndex={-1}`.
- **`overflow: hidden` não recorta**: o PPTX não tem recorte; vira `css-not-emitted` e os filhos saem inteiros. Dimensione o conteúdo para caber.
- **`borderRadius` + borda só de um lado** não sai no PPTX (a linha sai reta): use `borderTop` sem raio, ou raio + `boxShadow` (§3).
- **Dois `marginTop="auto"` irmãos** dividem o espaço livre igualmente (como no CSS).
- **`1fr` cresce com a palavra mais longa**: cartões com valores longos num grid `repeat(n, 1fr)` empurram o grid para fora do slide. Use `repeat(n, minmax(0, 1fr))` (§3).
- **`Chart` sem tamanho** é erro de estrutura: `flex={1}`, `width`/`height` ou célula de grid. Numa coluna de altura pelo conteúdo, `flex` não tem o que ocupar.
- **`flex={1}` em Text dentro de coluna** de altura pelo conteúdo colapsa o texto (área 0 pt → `text-overflow` "A área disponível para o texto é 0 pt"). Use `flex` em Text só em row.
- **`flex={1}` num filho anula o `justifyContent`** do pai: o filho ocupa a sobra e não há o que centralizar.
- **`width="50%"` + `gap`** numa row soma mais que 100%: use `flex={1}` ou grid.
- **Tamanho fixo encolhe** (`flexShrink` padrão é 1): um marcador `width={8}` numa row apertada vira elipse achatada. `flexShrink={0}` no que tem tamanho rígido.
- **`lineHeight` é múltiplo do `fontSize`** (CSS): `lineHeight={1}` aperta as linhas (menor que a altura natural). Para "normal", omita.
- **Borda ocupa espaço**: `border="6px solid …"` num Box de altura fixa tira 12 pt da área de conteúdo; um texto que cabia pode estourar.
- **Margens contam**: filhos com `marginTop`/`marginBottom` somam na altura do pai; o `box-overflow` diz quanto.
- **`{ tall: 24 }` sem `base`** é erro. Sempre `{ base: 20, tall: 24 }`.
- **Armadilhas de props responsivas e de dados:**
  - `width="auto"` (e `height`, `min*`, `top/left…`, `{ base: 'auto', tall: 230 }`) vale, como no CSS; `maxWidth="none"` também.
  - `flex={0}` **não** é "sem flex": é base 0 sem crescer, e um Text numa linha fica com 0 pt (o diagnóstico diz `Causa provável: flex={0}`). Para "não cresce", `flexGrow={0}` ou `flex="0 0 auto"`; nunca `flex={{ base: 0, … }}`.
  - Um `Span` herda o `letterSpacing` do Text; dê o dele (`letterSpacing={0}`) para a unidade pequena ao lado de um número de tracking fechado.
  - Nos dados do gráfico, `null` é o ponto vazio (a linha quebra) e `NaN`/`Infinity` é erro com o ponto (`data.series[i].values[j]`); `Number('')` é 0, não vazio.
- **Decoração fora do slide** (o símbolo cortado pela borda, `right={-120}`): é recorte do próprio slide, que PowerPoint e Keynote fazem na apresentação; no modo de edição a forma aparece inteira, passando da borda.
- **`wide` vence `tall`**: num tamanho que é os dois, `{ base: 20, tall: 24, wide: 26 }` dá 26. O preset `wide` (960×540) **não** é `tall`; 16x10 (proporção 1,6) também **não**: cai no `base`.
- **Não dá para desligar uma prop por breakpoint** (`{ base: '80%', tall: undefined }` continua `'80%'`): dê outro valor, ou esconda o nó inteiro com `display`.
- **Props da 0.x** (`direction`, `align`, `justify`, `grow`, `shrink`, `fill`, `stroke`, `radius` em Box; `size`, `weight`, `italic`, `font`, `align` em Text) saíram na 1.0 e param o build com a troca: escreva CSS (a tabela de trocas está no apêndice).
- **`paginate` em row ou absoluto**: absoluto é erro; numa row a divisão é por colunas estreitas. Pagine uma coluna.
- **`\n` para quebrar linha**: não precisa; `\n` cria parágrafo novo.
- **Fonte diferente de Arial sem registrar** → `font-missing`. Omita `fontFamily` ou registre a família.
- **`position="absolute"` para posicionar conteúdo**: não faça; absoluto é só decoração. Conteúdo vai em fluxo (use grid, `margin`, `justifyContent`).
- **Caminhos de imagem** são relativos ao arquivo do deck (`'./assets/chart.png'`), não à pasta de onde o comando roda.
- **O gráfico real não é o do PNG**: PowerPoint e Keynote redesenham o gráfico dentro do frame. Não ajuste números pelo PNG.
- **Vírgula decimal**: no `Chart`, `values` são números (`52.4`); na `Table`, células são texto (`'52,4'`).
- **Conector não desvia de obstáculos**: com `auto`, uma linha pode atravessar um cartão no meio do caminho. Escolha `fromSide`/`toSide` (e `route="elbow"`) olhando o PNG; dois conectores do mesmo lado saem do mesmo ponto.
- **`Connector` não é caixa**: nada de `margin`, `position`, `backgroundColor` nele (erro de estrutura). Ele também não tem `id`.
- **`id` repetido** no mesmo slide é erro (cuidado com `.map` que gera ids iguais: use `id={item.key}`). Em slides diferentes, pode repetir.
- **Texto dentro de `Box shape`** fica no retângulo do padding, não na forma: losango, hexágono e paralelogramo precisam de `padding` lateral; `callout` tem a ponta **fora** do frame (deixe espaço embaixo).
- **Ícone com gradiente vira imagem** (`icon-rasterized`): não muda de cor nem é editável. Para recolorir, o SVG precisa usar `currentColor` ou preto.
- **`Path` com arco (`A`)** é aproximado por cúbicas (erro < 0,1 % do raio): invisível, mas o PowerPoint mostra pontos de Bézier ao editar.
- **Peso sem face vira aviso, não negrito sintético**: `fontWeight={600}` com só regular e bold registrados usa a bold (a 100) sem aviso; `fontWeight={900}` usa a bold **com** `font-weight-fallback`. Registre as faces que o deck usa.
- **`Inter SemiBold` só aparece onde está instalada** (ou embutida, no PowerPoint): no Keynote de quem não tem a fonte, o texto cai para a família base.
- **`slide:N` é o slide do seu `<Deck>`**, não o do arquivo gerado (a paginação desloca os números; a engine traduz).
- **`Text paginate` não encolhe**: se a fonte ficar grande demais, diminua `fontSize`; e ele precisa de altura (`flex={1}` numa coluna).
- **Rodapé por cima do corpo**: o `footer` não ocupa espaço; sem `padding` inferior no Slide, o texto do corpo passa por baixo dele.
- **Cor do tema só com hex exato**: `#2F6FED` no tema e `#2F6FEE` no slide não casam (fica hex fixo). Use os mesmos valores no tema e no deck (num DS, `themeOf(tokens, mapa)` do `@pptsx/ds-kit`).
- **Tema na config, não no deck**: `theme` e `document` vêm do `pptsx.config.ts` da pasta do deck.
- **Placeholder vem do 1º uso**: o layout guarda posição e estilo do 1º slide que o usa; num tamanho em que o 1º slide tem título maior, o layout também tem.
- **Master não faz layout**: o PowerPoint não reposiciona nada pelo placeholder quando o texto muda; a engine já calculou cada slide.
- **Notas com `slide:N`** saem como texto (link de nota só para URL).
- **`stackedBar100` não precisa somar 100**: o PPTX calcula a participação; passe os valores absolutos.
- **`barH` segue a ordem dos dados**: a 1ª categoria fica no topo. Para um ranking, ordene do maior para o menor.
- **Linha coberta por merge não repete a célula**: com `rowSpan: 3`, as duas linhas de baixo têm uma célula a menos; repetir dá "tem N células para M colunas".
- **Merge não cruza parte**: com `Table paginate`, um `rowSpan` nunca é cortado; um grupo grande vai inteiro para o slide seguinte e pode deixar a parte anterior curta.
- **Ícone na célula não é parte da tabela** (`table-cell-icon`): é uma forma por cima; e a célula com ícone não quebra linha.
- **Rótulo escuro em série escura**: os rótulos do gráfico usam a cor de texto herdada (sem diagnóstico); confira no PNG.
- **O JS do deck é um subconjunto:** funções puras, sem classes, `async`, rede nem `process`; ordem alfabética com `a.localeCompare(b)` (acentos no lugar certo; opções `numeric` e `sensitivity`, outra é erro; o idioma não muda a ordem: o `ñ` fica junto do `n`); regex com grupos com nome, sem lookahead nem backreference (agrupe milhar com `toLocaleString('pt-BR')`, que ignora as opções e mostra até 3 casas: arredonde antes); `new URL(x, import.meta.url)` dá o caminho (`.pathname`, `.href`); há `decodeURIComponent`/`encodeURIComponent`. `node:fs` só lê, e só a pasta do deck, da config e dos módulos importados: caminho relativo vale a partir do arquivo que chama (dados ao lado do deck: `readFileSync('./dados/x.csv', 'utf8')`), não do diretório de onde o comando roda.
- **`cell()` recebe o valor cru**: `typeof value === 'number'` só se a célula foi escrita como número; devolva `text` para formatar.
- **Diagrama com `position="absolute"`** funciona, mas não se adapta a 4:3; prefira grid com `placeItems="center"` e tamanhos fixos nos nós.

## Apêndice — Migrando de 0.x

Na 1.0 as props antigas (aliases da 0.x) **foram removidas**: o build para com `Prop "size" de <Text>: removida na 1.0; troque por fontSize` e o `pptsx-rs lint` mostra o mesmo achado (`legacy-prop`, error), com o arquivo e a troca. O binário não reescreve o fonte: troque à mão pela tabela, um achado de cada vez, e confira com `pptsx-rs check` que o layout não mudou. **Não eram aliases (continuam válidas):** `size` de `Chart`/`Icon` e de componentes de um DS, `fill`/`radius`/`stroke`/`strokeWidth` de `Shape`/`Path`, `fill` em `Table.header`, `fit`/`minSize`/`maxLines`/`nowrap` de `Text`, `background` CSS com cor.

| 0.x | 1.0 | nota |
|---|---|---|
| `direction="row"` (Box, Slide) | `display="flex"` (Box) / `flexDirection="row"` (Slide) | Box sem `display` continua coluna; `direction={expr}` → `display="flex" flexDirection={expr}` |
| `direction="column"` | (padrão) ou `flexDirection="column"` | |
| `align="start\|center\|end\|stretch\|baseline"` (Box) | `alignItems="flex-start\|center\|flex-end\|stretch\|baseline"` | |
| `justify="start\|center\|end\|between\|around\|evenly"` | `justifyContent="flex-start\|center\|flex-end\|space-between\|space-around\|space-evenly"` | ternário de literais também migra |
| `grow={1}` | `flex={1}` | `flex={1}` = `1 1 0%` |
| `grow={0}` | `flexGrow={0}` | **não** `flex={0}`: no CSS é `0 1 0%` e zera o item; em expressão, `flex="0 1 auto"` |
| `shrink={0}` | `flexShrink={0}` | |
| `fill="#…"` (Box, Slide) | `backgroundColor="#…"` | |
| `stroke="#…"` / `strokeWidth={2}` (Box) | `outline="2px solid #…"` | como o `stroke` antigo, não ocupa espaço (`border` ocupa) |
| `radius={8}` (Box) | `borderRadius={8}` | |
| `background={{ image }}` (Slide) | `backgroundImage="url(…)"` | `background="#…"` (cor) continua valendo |
| `size={20}` (Text, Table) | `fontSize={20}` | herda de Slide/Box |
| `weight="bold"` | `fontWeight="bold"` | em `Span` também |
| `italic` / `italic={false}` | `fontStyle="italic"` / `fontStyle="normal"` | em `Span` também; `normal` desliga o herdado |
| `font="Inter"` | `fontFamily="Inter"` | |
| `align="center"` (Text) | `textAlign="center"` | herda |
| `fit="cover"` (Image) | `objectFit="cover"` | |
| `showValues` (Chart) | `labels` | |
| `lineHeight={1.2}` (multiplicava a altura natural) | `lineHeight={1.38}` (≈ 1,2 × 1,15) ou `'normal'` | agora número = múltiplo do `fontSize`; `lineHeight={1}` antigo = `'normal'` |
| Box row + `Shape` barra ao lado do título | `borderLeft="6px solid #…"` + `paddingLeft` no `Text` | |
| Box só para empurrar (padding/grow vazio) | `marginTop="auto"` / `margin` | |
| decoração absoluta antes do conteúdo | a mesma, com `zIndex={-1}` | antes a ordem do código bastava |
