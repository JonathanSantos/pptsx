import { Box, Chart, Deck, Slide, Text, defineDeck } from 'pptsx';
import type { Children } from 'pptsx';

// Os estilos por série do gráfico nativo (linha grossa, um ponto em destaque, rótulos escolhidos): o deck da lista
// de validação no PowerPoint, porque a prévia só prova o que o motor desenha.
const ink = '#0B1020';
const muted = '#5A6385';
const accent = '#C2371B';

const months = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun'];
const followers = [18, 24, 31, 39, 50, 61];
const regions = ['Sul', 'Sudeste', 'Norte', 'Nordeste'];
const sales = [32, 58, 21, 40];

/** `null` mantém a cor da série; só o ponto `at` muda. */
const highlight = (count: number, at: number) => Array.from({ length: count }, (_, i) => (i === at ? accent : null));

const Page = ({ title, note, children }: { title: string; note: string; children?: Children }) => (
  <Slide padding={40} gap={12} backgroundColor="#FFFFFF" color={ink}>
    <Text fontSize={26} fontWeight="bold">{title}</Text>
    <Box flex={1}>{children}</Box>
    <Text fontSize={12} color={muted}>{note}</Text>
  </Slide>
);

export default defineDeck(() => (
  <Deck>
    <Page title="Linha de 4 pt com o último ponto em destaque" note="Rótulos só no primeiro e no último ponto (labelPoints).">
      <Chart kind="line" flex={1} colors={[ink]} yAxis={{ grid: false, hidden: true }}
        data={{ categories: months, series: [{ name: 'Seguidores (mil)', values: followers, lineWidth: 4, pointColors: highlight(months.length, 5), labelPoints: [0, -1] }] }} />
    </Page>
    <Page title="Barras com uma região em destaque" note="A cor de uma barra só (pointColors), com o gráfico ainda editável.">
      <Chart kind="bar" labels flex={1} colors={['#8A93B8']}
        data={{ categories: regions, series: [{ name: 'Vendas (R$ mi)', values: sales, pointColors: highlight(regions.length, 1) }] }} />
    </Page>
    <Page title="Linha com um mês sem dado" note="null deixa a lacuna: a linha quebra em abril.">
      <Chart kind="line" labels flex={1} colors={[ink]}
        data={{ categories: months, series: [{ name: 'Pedidos', values: [12, 15, 14, null, 19, 22], lineWidth: 3 }] }} />
    </Page>
  </Deck>
));
