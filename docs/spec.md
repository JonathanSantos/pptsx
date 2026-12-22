# Spec — pptsx: TSX → PPTX num binário em Rust

13 de out. de 2026 · Jonathan Reis dos Santos · revista em 22 de dez. de 2026, na 1.2.0

> A primeira versão desta spec descrevia o MVP, com um motor em TypeScript sobre Node. Ele saiu do projeto: a única solução é o binário em Rust que interpreta o TSX, mais rápido e mais prático de compartilhar entre máquinas. O texto do MVP está no histórico do git.

## Objetivo

Um dev ou um agente descreve slides em TSX, sem coordenadas, e recebe um `.pptx` editável que se adapta sozinho a mais de um tamanho de slide.

Hipóteses:
1. **Layout automático é viável:** posições calculadas como as do CSS ficam corretas no PowerPoint.
2. **Texto medido bate com o renderizador:** o erro é pequeno o bastante para não cortar nem sobrar espaço visível.
3. **Responsividade é real:** o mesmo deck gera 16:9 e 4:3 sem mudar código; quando algo não cabe, o motor encolhe a fonte ou avisa.
4. **A API é boa para agentes:** um LLM escreve um slide novo só com primitivas e componentes, e corrige problemas a partir dos diagnósticos.

## Por que um binário só

- **Compartilhar é copiar um arquivo.** Não há Node, `npm install` nem `node_modules` no fluxo de quem usa ou cria um design system.
- **É rápido o bastante para iterar.** O `check` de um deck comum leva poucos milissegundos.
- **O mesmo resultado em qualquer máquina.** As fontes padrão, o guia, os tipos do editor, o `@pptsx/ds-kit` e o `@pptsx/ds` vão dentro do binário; `Date` e `Math.random` não existem num deck.

## Escopo

**Dentro:** primitivas de slide, texto rico, imagem, formas, ícones, conectores, tabelas e gráficos nativos · CSS como props (box model, flexbox, grid, posição, herança, valores por tamanho) · medição com a fonte real · ajuste do que não cabe (encolher, cortar, paginar) · diagnósticos com path e causa · tema, layouts, seções e notas no arquivo · PNG por slide, overview e PDF · lint com regras do design system · servidor MCP e skill para agentes.

**Fora:** animações e transições · hifenização · checagem de tipos (fica com o editor) · qualquer coisa que só faça sentido com uma marca (fica no design system).

**Sem decisão ainda:** partir de um `.pptx` ou `.potx` existente · vídeo e áudio.

O que ainda falta está no [README do crate](../packages/pptsx-rs/README.md#o-que-falta).

## Peças

| Peça | Escolha | Papel |
|---|---|---|
| Leitura do TSX | `oxc` | só o parse; os tipos são ignorados |
| Execução do deck | interpretador próprio de um subconjunto do JavaScript | TSX → árvore de elementos, com teto de passos |
| Layout | port do Yoga 3.2.1 e grid próprio | flexbox e CSS Grid; x, y, largura, altura |
| Texto | `rustybuzz` | shaping, kerning e métricas da fonte |
| Saída | OOXML escrito direto, `zip` | o `.pptx` |
| Preview | SVG → `resvg` | PNG por slide e overview |
| PDF | a árvore do `resvg` → `pdf-writer` | páginas vetoriais |
| Agentes | JSON-RPC por stdio | servidor MCP no próprio binário |
| Testes | `cargo test` | unitários, de ponta a ponta e sete decks de referência |

Mapa dos módulos: [README do crate](../packages/pptsx-rs/README.md#como-funciona). Convenções: `CLAUDE.md`.

## API para o dev

O dev nunca escreve coordenadas. Componentes e layouts são funções puras `(props) => elemento`.

```tsx
import { Box, Deck, Shape, Slide, Text, defineDeck } from 'pptsx';

const Bullets = ({ items }: { items: string[] }) => (
  <Box gap={12}>
    {items.map((item) => (
      <Box display="flex" gap={10} alignItems="center">
        <Shape kind="ellipse" width={8} height={8} backgroundColor="#4F5BFF" />
        <Text fontSize={20} minSize={14} flex={1}>{item}</Text>
      </Box>
    ))}
  </Box>
);

export default defineDeck((ctx) => (
  <Deck>
    <Slide padding={40} gap={20}>
      <Text fontSize={{ base: 28, wide: 36 }} fontWeight="bold">Resultados do trimestre</Text>
      <Bullets items={['Receita cresceu 18%', 'Churn caiu para 2,1%', `Gerado em ${ctx.name}`]} />
    </Slide>
  </Deck>
));
```

Medidas em pt ou `"50%"`. `ctx` traz `name`, `width`, `height`, `aspect`, `scale`, `lang` e `params`. A referência completa das primitivas é o guia embutido no binário ([`agent-guide.md`](../packages/pptsx-rs/assets/agent-guide.md)).

## Arquitetura

Funções puras por tamanho: árvore entra, árvore sai; ler e gravar arquivo fica nas bordas.

```text
TSX → árvore de elementos → validação → resolve (CSS, herança, tamanho)
    → paginação → layout ↔ ajuste → frames → diagnósticos
    → OOXML (.pptx)   e   SVG → PNG / PDF
```

## Medição de texto

- De fábrica só há Arial, medida com a Liberation Sans (mesmas métricas); outras fontes entram pela config.
- Fonte não registrada é diagnóstico, nunca troca silenciosa.
- Quebra gulosa por palavra em 97% da largura da área (`textSafety`), uma folga para o PowerPoint não quebrar a linha de novo; a caixa sai com a largura cheia.
- Por padrão cada linha medida vira uma quebra no arquivo (`lineBreaks: 'forced'`), para o PowerPoint mostrar o mesmo que o PNG.

## Ajuste e diagnósticos

| `fit` | Comportamento | Severidade |
|---|---|---|
| `shrink` (padrão) | o maior corpo entre `fontSize` e `minSize` em que o texto cabe | info se coube; error se nem no mínimo |
| `truncate` | corta a última linha visível com reticências | warning |
| `error` | não ajusta | error |

`minSize` padrão: 75% do `fontSize`, e nunca menos de 10 pt. Um diagnóstico traz tamanho, slide, severidade, código, `path` com o nome dos componentes, mensagem escrita para quem vai corrigir e dados.

## Tamanhos

| Preset | pol | pt |
|---|---|---|
| `16x9` (padrão) | 10 × 5,625 | 720 × 405 |
| `16x10` | 10 × 6,25 | 720 × 450 |
| `4x3` | 10 × 7,5 | 720 × 540 |
| `wide` | 13,333 × 7,5 | 960 × 540 |
| `<L>x<A>in` | à escolha | × 72 |

## Saída

```text
dist/
├── deck.16x9.pptx
├── deck.16x9.overview.png
├── deck.16x9/slide-01.png
└── deck.diagnostics.json
```

Código de saída 1 se houver diagnóstico `error` ou se algum arquivo não puder ser gravado.

## Critérios de sucesso

Marcados pelo que os relatórios de [`work/reports/`](work/reports) registram.

- [x] O mesmo deck gera 16:9 e 4:3 sem alteração no código
- [x] Cada build gera PNG por slide e overview por tamanho
- [x] Slide lotado encolhe a fonte ou vira `error` com o path correto
- [x] Texto, formas, tabelas e gráficos são nativos e editáveis
- [x] Um agente, só com o guia, escreve um deck e corrige os erros lendo os diagnósticos
- [x] O preview bate com o Keynote nas amostras de calibração
- [ ] O preview bate com o PowerPoint ([lista de validação](work/VALIDACAO-DONO.md))
- [ ] Abre aceitavelmente no Google Slides, com as diferenças anotadas

## Riscos e decisões

| Item | Tipo | Tratamento |
|---|---|---|
| A medição diverge do renderizador | Risco | calibração, `textSafety` e quebras gravadas no arquivo |
| Google Slides e Keynote com espaçamento diferente | Risco | medir e anotar |
| A fonte da marca não está na máquina de quem abre | Risco | `embedFonts` e aviso no lint |
| Motor em TypeScript | Decisão | saiu do projeto; só o binário em Rust |
| Animações | Decisão | fora |
| Marca no núcleo | Decisão | fora; se o núcleo precisa do nome de um componente, falta um gancho |
