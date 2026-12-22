/** O guia do DS: uma página, para o agente ler antes do primeiro deck (MCP `guide`, `references/ds.md` da skill). */
export const GUIDE = `# @pptsx/ds

## Como usar

O \`@pptsx/ds\` vem dentro do binário: o import funciona em qualquer pasta, sem \`init\`, sem config e sem instalar nada.

\`\`\`tsx
import { Content, Cover, Deck, Stats, defineDeck } from '@pptsx/ds';

export default defineDeck(() => (
  <Deck>
    <Cover title="Resultados do trimestre" subtitle="Apresentação ao conselho" date="Março de 2026" />
    <Content title="Receita cresceu acima do custo" kicker="Indicadores" align="bottom">
      <Stats items={[{ value: 'R$ 52,4 mi', label: 'Receita líquida' }, { value: '18,6%', label: 'Margem operacional' }]} />
    </Content>
  </Deck>
));
\`\`\`

- O \`Deck\` é o do \`@pptsx/ds\` (não o do \`pptsx\`): é ele que grava as cores da marca no tema do arquivo.
- Dentro do \`Deck\` vão os slides inteiros: \`Cover\`, \`Section\`, \`Content\`, \`Closing\`. Um \`Slide\` do \`pptsx\` também vale, para o que o DS não tem.
- Dentro de um \`Content\` vai um bloco: \`Bullets\`, \`Stats\`, \`BigNumber\`, \`Columns\`, \`Steps\`, \`Quote\`, \`Graph\`, \`DataTable\`. Dois blocos lado a lado: \`Split\`. Primitivas do \`pptsx\` (\`Box\`, \`Text\`, \`Image\`) também valem.
- O mesmo deck serve para \`16x9\`, \`4x3\` e \`wide\`.
- Prop com nome errado ou faltando é erro na hora (\`deck-error\`), com o nome certo na mensagem.

Dois blocos no mesmo slide:

\`\`\`tsx
<Content title="Três frentes puxaram o trimestre" kicker="Operação">
  <Split
    ratio="3:2"
    left={<Bullets items={[{ title: 'Malha Sul', text: 'Duas rotas novas reduziram o prazo em um dia.' }, { title: 'Contratos anuais', text: 'Onze clientes migraram do frete avulso.' }]} />}
    right={<BigNumber value="−1 dia" label="no prazo médio de entrega da região Sul." />}
  />
</Content>
\`\`\`

## Marca

\`brand()\` devolve os mesmos componentes com os tokens de uma marca. Chame uma vez, no topo do deck:

\`\`\`tsx
import { brand, defineDeck } from '@pptsx/ds';

const { Deck, Cover, Content, Bullets } = brand({ accent: '#E30613', mode: 'dark', org: 'Aurora Logística' });
\`\`\`

- \`accent\`: a cor de destaque, em hex. Se ela não se lê como texto sobre o fundo (um amarelo no branco), os números em destaque ficam na cor do texto e a marca fica nos fios e nos gráficos.
- \`mode\`: \`'light'\` (padrão) ou \`'dark'\`. No escuro, todos os slides ficam escuros, a \`Section\` inclusive.
- \`org\`: o nome que aparece na capa e no cabeçalho.
- \`font\`: a família da fonte (do sistema, ou registrada em \`fonts\` no \`pptsx.config.ts\`).
- \`brand()\` também devolve \`tokens\` (as cores: \`tokens.color.ink\`, \`dim\`, \`line\`, \`soft\`, \`accent\`, \`accentText\`, \`paper\`). \`paper\` é sempre o fundo e \`ink\` o texto: no modo escuro, \`paper\` é o escuro: use-os no que montar com primitivas, em vez de cores soltas.

## Escrita

- O \`title\` do \`Content\` diz a conclusão do slide ("Receita cresceu acima do custo"), não o assunto ("Receita").
- Um bloco por slide; dois com \`Split\`. Se não cabe, é outro slide.
- \`align\` do \`Content\`: \`'top'\` para listas, tabelas e gráficos; \`'center'\` para \`Columns\`, \`Steps\` e \`Quote\`; \`'bottom'\` para \`Stats\`.
- \`Graph\` precisa de altura: sozinho no \`Content\` ele ocupa a área livre; num \`Split\`, também.
- Números já formatados, como texto: \`'R$ 52,4 mi'\`, \`'18,6%'\`.

## Quanto cabe

Medido no 16:9, o formato mais apertado, com \`lead\` e \`source\` no \`Content\`. Perto do limite o texto encolhe um ou dois pontos (\`text-shrunk\`, info); além dele, o \`check\` dá erro com o nome do componente.

| componente | limite |
|---|---|
| \`Bullets\` | 6 itens só com título, ou 5 com texto de uma linha (sem \`lead\` no \`Content\`); dentro de um \`Split\`, 3 com texto |
| \`Stats\` | 4 itens com \`value\` de até 10 letras (\`'R$ 52,4 mi'\`); dentro de um \`Split\`, 2 |
| \`BigNumber\` | \`value\` de até 10 letras numa coluna de \`Split\` |
| \`Columns\` | 4 colunas com uma frase de umas 55 letras cada |
| \`Steps\` | 5 passos com uma frase de umas 45 letras cada |
| \`Quote\` | umas 150 letras; mais do que isso, tire o \`lead\` do \`Content\` |
| \`Content\` | \`title\` em uma linha (umas 45 letras em corpo cheio; até 60 encolhendo) |
`;
