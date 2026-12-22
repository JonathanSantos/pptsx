import { Box, Chart, Table, Text, type ChartProps, type Child, type TableProps } from 'pptsx';
import { defineComponent } from '@pptsx/ds-kit';
import { guard, sized } from './guard.ts';
import { s, type Tokens } from './tokens.ts';

/** Um item com título e, se quiser, uma explicação. */
export interface Item {
  readonly title: string;
  readonly text?: string;
}

export interface BulletsProps {
  /** De 2 a 6 itens: uma frase curta (`string`) ou `{ title, text? }` (`title` em negrito, `text` é a explicação de uma linha). Mais de 4 viram duas colunas no 16:9; num `Split`, até 3 com texto. */
  readonly items: readonly (string | Item)[];
}

export interface Stat {
  /** O número já formatado: `'R$ 52,4 mi'`, `'18,6%'`. Até umas 10 letras. */
  readonly value: string;
  /** O que o número mede. */
  readonly label: string;
  /** Comparação ou meta, em poucas palavras. */
  readonly note?: string;
}

export interface StatsProps {
  /** De 2 a 4 indicadores, cada um `{ value, label, note? }`: `value` é o número já formatado como texto (`'R$ 52,4 mi'`, até 10 letras), `label` diz o que ele mede e `note` é a comparação ou a meta. */
  readonly items: readonly Stat[];
  /** Índice (a partir de 0) do indicador que leva a cor de destaque; padrão 0. `-1` = nenhum. */
  readonly highlight?: number;
}

export interface BigNumberProps {
  /** O número, curto: `'−1 dia'`, `'52,4'`. Até umas 8 letras. */
  readonly value: string;
  /** O que ele mede, numa frase. */
  readonly label: string;
}

export interface ColumnsProps {
  /** De 2 a 4 colunas, cada uma `{ title, text? }`: `title` curto e `text` com uma ou duas frases. */
  readonly items: readonly Item[];
}

export interface StepsProps {
  /** De 2 a 5 passos, na ordem, cada um `{ title, text? }`: o número é posto pelo componente. */
  readonly items: readonly Item[];
}

export interface QuoteProps {
  /** A citação, sem aspas: até umas 180 letras. */
  readonly text: string;
  readonly author?: string;
  /** Cargo ou origem de quem disse. */
  readonly role?: string;
}

export interface SplitProps {
  /** O bloco da esquerda (um elemento). */
  readonly left: Child;
  /** O bloco da direita (um elemento). */
  readonly right: Child;
  /** Proporção das colunas; padrão `'1:1'`. No 4:3 as duas viram linhas. */
  readonly ratio?: '1:1' | '3:2' | '2:3';
}

/** As props do `Chart` do pptsx; as cores e a fonte vêm da marca. */
export type GraphProps = ChartProps;
/** As props da `Table` do pptsx; cabeçalho, grade e corpo vêm da marca. */
export type DataTableProps = TableProps;

const RATIOS = { '1:1': 'minmax(0, 1fr) minmax(0, 1fr)', '3:2': 'minmax(0, 3fr) minmax(0, 2fr)', '2:3': 'minmax(0, 2fr) minmax(0, 3fr)' } as const;
const columns = (n: number) => `repeat(${n}, minmax(0, 1fr))`;
/** Colunas lado a lado; no 4:3, com mais de `max` itens, duas por linha. */
const grid = (n: number, max: number) => ({ base: columns(n), tall: n > max ? columns(2) : columns(n) });
const MAX_BULLETS = 6;
const BULLETS_ONE_COLUMN = 4;
const BULLET_COMFORTABLE = { title: 14, text: 12, pad: 7 };
const BULLET_DENSE = { title: 13, text: 11, pad: 6 };
/** Altura que o gráfico pede quando a linha não lhe dá nenhuma (o bloco de cima de um `Split` no 4:3). */
const MIN_GRAPH_HEIGHT = 110;
const MAX_STATS = 4;
/** Até onde o número encolhe numa coluna estreita (dentro de um `Split`) antes de virar erro. */
const MIN_STAT = 20;
const MIN_BIG_NUMBER = 34;
/** O corpo do número: com quatro lado a lado no 16:9 a coluna é estreita; no 4:3 eles viram duas linhas. */
const statSize = (n: number) => (n > 3 ? { base: 30, tall: 36, wide: 40 } : s(36));
const itemOf = (item: string | Item): Item => (typeof item === 'string' ? { title: item } : item);

export const createBlocks = (t: Tokens) => {
  const c = t.color;

  const Bullets = defineComponent<BulletsProps>(
    {
      name: 'Bullets',
      ds: '@pptsx/ds',
      guide: 'Lista de 2 a 6 pontos, cada um com título e uma explicação curta (mais de 4 viram duas colunas no 16:9).',
      catalog: [{ name: 'tres', props: { items: [{ title: 'Malha Sul', text: 'Duas rotas novas reduziram o prazo médio em um dia.' }, { title: 'Armazém de Betim', text: 'A operação em dois turnos dobrou a expedição.' }, { title: 'Contratos anuais', text: 'Onze clientes migraram do frete avulso.' }] } }],
    },
    guard<BulletsProps>('Bullets', ['items'], [], ({ items }) => {
      const list = sized('Bullets', 'items', items, MAX_BULLETS).map(itemOf);
      // Mais de quatro pontos não cabem empilhados no 16:9: viram duas colunas (no 4:3, mais alto, seguem em uma).
      const dense = list.length > BULLETS_ONE_COLUMN;
      const size = dense ? BULLET_DENSE : BULLET_COMFORTABLE;
      const row = (item: Item) => (
        <Box paddingTop={s(size.pad)} paddingBottom={s(size.pad)} borderBottom={`1px solid ${c.line}`} gap={s(2)}>
          <Text fontSize={s(size.title)} fontWeight={item.text === undefined ? 'normal' : 'bold'} lineHeight={1.3}>{item.title}</Text>
          {item.text === undefined ? null : <Text fontSize={s(size.text)} color={c.dim} lineHeight={1.35}>{item.text}</Text>}
        </Box>
      );
      if (!dense) return <Box>{list.map(row)}</Box>;
      // Colunas em flex e não em grid: linha de grid `auto` não encolhe o texto quando a área é curta.
      const half = Math.ceil(list.length / 2);
      return (
        <Box display='flex' flexDirection={{ base: 'row', tall: 'column' }} columnGap={s(28)}>
          <Box flex={{ base: 1, tall: 'none' }} minWidth={0}>{list.slice(0, half).map(row)}</Box>
          <Box flex={{ base: 1, tall: 'none' }} minWidth={0}>{list.slice(half).map(row)}</Box>
        </Box>
      );
    }),
  );

  const Stats = defineComponent<StatsProps>(
    {
      name: 'Stats',
      ds: '@pptsx/ds',
      guide: 'De 2 a 4 números lado a lado, um em destaque.',
      catalog: [{ name: 'tres', props: { items: [{ value: 'R$ 52,4 mi', label: 'Receita líquida', note: '+14,2% sobre o T3' }, { value: '18,6%', label: 'Margem operacional', note: '+2,1 pontos' }, { value: '96,3%', label: 'Entregas no prazo', note: 'meta de 95%' }] } }],
    },
    guard<StatsProps>('Stats', ['items'], ['highlight'], ({ items, highlight }) => (
      <Box display='grid' gridTemplateColumns={grid(items.length, 3)} gap={s(28)}>
        {sized('Stats', 'items', items, MAX_STATS).map((item, i) => (
          <Box borderTop={`1px solid ${c.ink}`} paddingTop={s(12)} gap={s(4)}>
            <Text fontSize={s(12)} color={c.dim}>{item.label}</Text>
            <Text fontSize={statSize(items.length)} fontWeight='bold' lineHeight={1.05} color={i === (highlight ?? 0) ? c.accentText : c.ink} nowrap minSize={s(MIN_STAT)} fitGroup='ds-stats'>{item.value}</Text>
            {item.note === undefined ? null : <Text fontSize={s(12)} color={c.dim}>{item.note}</Text>}
          </Box>
        ))}
      </Box>
    )),
  );

  const BigNumber = defineComponent<BigNumberProps>(
    { name: 'BigNumber', ds: '@pptsx/ds', guide: 'Um número só, grande, com a frase que o explica. Vai bem ao lado de um `Bullets` num `Split`.', catalog: [{ name: 'prazo', props: { value: '−1 dia', label: 'no prazo médio de entrega da região Sul, de 3,8 para 2,8 dias.' } }] },
    guard<BigNumberProps>('BigNumber', ['value', 'label'], [], ({ value, label }) => (
      <Box gap={s(6)}>
        <Text fontSize={s(64)} fontWeight='bold' lineHeight={1} color={c.accentText} nowrap minSize={s(MIN_BIG_NUMBER)}>{value}</Text>
        <Text fontSize={s(13)} color={c.dim} lineHeight={1.35}>{label}</Text>
      </Box>
    )),
  );

  const Columns = defineComponent<ColumnsProps>(
    {
      name: 'Columns',
      ds: '@pptsx/ds',
      guide: 'De 2 a 4 colunas de texto com título: comparações, antes e depois, opções.',
      catalog: [{ name: 'tres', props: { items: [{ title: 'Hoje', text: 'Frete avulso responde por 62% da receita.' }, { title: 'Em 2027', text: 'Contratos anuais passam de metade da base.' }, { title: 'Como', text: 'Preço fechado por rota e prazo garantido.' }] } }],
    },
    guard<ColumnsProps>('Columns', ['items'], [], ({ items }) => (
      <Box display='grid' gridTemplateColumns={grid(items.length, 3)} gap={s(28)}>
        {sized('Columns', 'items', items, 4).map((item) => (
          <Box borderTop={`1px solid ${c.ink}`} paddingTop={s(12)} gap={s(6)}>
            <Text fontSize={s(16)} fontWeight='bold' lineHeight={1.2}>{item.title}</Text>
            {item.text === undefined ? null : <Text fontSize={s(13)} color={c.dim} lineHeight={1.4}>{item.text}</Text>}
          </Box>
        ))}
      </Box>
    )),
  );

  const Steps = defineComponent<StepsProps>(
    {
      name: 'Steps',
      ds: '@pptsx/ds',
      guide: 'Passos numerados em sequência: um plano, um processo.',
      catalog: [{ name: 'quatro', props: { items: [{ title: 'Piloto', text: 'Três clientes na rota Sul.' }, { title: 'Contrato', text: 'Modelo anual com preço fechado.' }, { title: 'Expansão', text: 'Sudeste no segundo semestre.' }, { title: 'Revisão', text: 'Margem por rota a cada trimestre.' }] } }],
    },
    guard<StepsProps>('Steps', ['items'], [], ({ items }) => (
      <Box display='grid' gridTemplateColumns={columns(items.length)} gap={s(22)}>
        {sized('Steps', 'items', items, 5).map((item, i) => (
          <Box borderTop={`2px solid ${i === 0 ? c.accent : c.line}`} paddingTop={s(10)} gap={s(5)}>
            <Text fontSize={s(22)} fontWeight='bold' color={c.accentText} lineHeight={1}>{String(i + 1)}</Text>
            <Text fontSize={s(15)} fontWeight='bold' lineHeight={1.2}>{item.title}</Text>
            {item.text === undefined ? null : <Text fontSize={s(12)} color={c.dim} lineHeight={1.4}>{item.text}</Text>}
          </Box>
        ))}
      </Box>
    )),
  );

  const Quote = defineComponent<QuoteProps>(
    { name: 'Quote', ds: '@pptsx/ds', guide: 'Uma citação com quem disse.', catalog: [{ name: 'cliente', props: { text: 'Pela primeira vez fechamos o ano sem um único atraso na rota de Porto Alegre.', author: 'Helena Prado', role: 'Diretora de operações, Mercantil Sul' } }] },
    guard<QuoteProps>('Quote', ['text'], ['author', 'role'], ({ text, author, role }) => (
      <Box gap={s(16)} maxWidth='86%'>
        <Box width={s(40)} height={s(4)} backgroundColor={c.accent} />
        <Text fontSize={s(26)} lineHeight={1.25}>{text}</Text>
        {author === undefined ? null : (
          <Box gap={s(2)}>
            <Text fontSize={s(13)} fontWeight='bold'>{author}</Text>
            {role === undefined ? null : <Text fontSize={s(12)} color={c.dim}>{role}</Text>}
          </Box>
        )}
      </Box>
    )),
  );

  const Split = defineComponent<SplitProps>(
    { name: 'Split', ds: '@pptsx/ds', guide: 'Dois blocos lado a lado (um em cima do outro no 4:3): `left` e `right` recebem um bloco cada.' },
    guard<SplitProps>('Split', ['left', 'right'], ['ratio'], ({ left, right, ratio }) => (
      // Empilhados (4:3), os dois blocos dividem a altura ao meio: numa linha `auto` um gráfico ficava só com a
      // altura mínima, e em flex os blocos encolhiam abaixo do conteúdo.
      <Box display='grid' gridTemplateColumns={{ base: RATIOS[ratio ?? '1:1'], tall: 'minmax(0, 1fr)' }} gridTemplateRows={{ base: 'minmax(0, 1fr)', tall: 'minmax(0, 1fr) minmax(0, 1fr)' }} gap={{ base: 32, tall: 24, wide: 43 }} flex={1} minHeight={0}>
        <Box justifyContent='center' minHeight={0}>{left}</Box>
        <Box justifyContent='center' minHeight={0}>{right}</Box>
      </Box>
    )),
  );

  const Graph = defineComponent<GraphProps>(
    { name: 'Graph', ds: '@pptsx/ds', guide: 'Gráfico nativo com as cores da marca. As props são as do `Chart` do pptsx (`kind`, `data`, `labels`, `legend`, eixos): guia §3 "Gráficos" e `references/props.md`.', catalog: [{ name: 'barras', fill: true, props: { kind: 'bar', labels: true, data: { categories: ['T1', 'T2', 'T3', 'T4'], series: [{ name: 'Receita', values: [38.2, 41.5, 46.9, 52.4] }] } } }] },
    (props) => <Chart flex={1} minHeight={s(MIN_GRAPH_HEIGHT)} color={c.ink} colors={[c.accent, c.dim, c.mute, c.ink]} {...(t.font === undefined ? {} : { fontFamily: t.font })} {...props} />,
  );

  const DataTable = defineComponent<DataTableProps>(
    {
      name: 'DataTable',
      ds: '@pptsx/ds',
      guide: 'Tabela com a grade e o texto da marca. As props são as da `Table` do pptsx (`columns` com `header` e `align`, `rows`): guia §3 "Tabelas" e `references/props.md`.',
      catalog: [{ name: 'regioes', props: { columns: [{ header: 'Região' }, { header: 'Receita (R$ mi)', align: 'right' }, { header: 'Prazo médio', align: 'right' }], rows: [['Sul', '18,2', '2,8 dias'], ['Sudeste', '24,9', '2,1 dias'], ['Nordeste', '9,3', '4,4 dias']] } }],
    },
    (props) => <Table fontSize={s(13)} color={c.ink} border={c.line} cellPadding={s(6)} header={{ color: c.ink, weight: 'bold' }} {...(t.font === undefined ? {} : { fontFamily: t.font })} {...props} />,
  );

  return { Bullets, Stats, BigNumber, Columns, Steps, Quote, Split, Graph, DataTable };
};
