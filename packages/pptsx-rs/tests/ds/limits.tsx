import { Deck, Cover, Section, Content, Closing, Bullets, Stats, BigNumber, Columns, Steps, Quote, Split, Graph, DataTable, defineDeck } from '@pptsx/ds';

const item = (title: string) => ({ title, text: 'Duas rotas novas entre Curitiba e Porto Alegre reduziram o prazo.' });
const stat = (value: string) => ({ value, label: 'Receita líquida do período', note: '+14,2% sobre o T3' });
const lead = 'A região Sul passou a entregar um dia mais rápido, e a margem acompanhou o ganho de escala.';
const chart = { categories: ['T1', 'T2', 'T3', 'T4'], series: [{ name: 'Receita', values: [38.2, 41.5, 46.9, 52.4] }, { name: 'Custo', values: [30.1, 31.9, 34.0, 36.2] }] };

export default defineDeck(() => (
  <Deck>
    <Cover title="Resultados do quarto trimestre de 2026 da Aurora" subtitle="Apresentação ao conselho de administração" date="Março de 2026" />
    <Section title="Operação, malha e armazéns no trimestre" lead={lead} />
    <Content title="Cinco frentes puxaram o resultado do quarto trimestre" kicker="Operação" key="k1">
      <Bullets items={['Malha Sul', 'Armazém de Betim', 'Contratos anuais', 'Frota própria', 'Roteirização'].map(item)} />
    </Content>
    <Content title="Seis pontos curtos, sem explicação" kicker="Operação" lead={lead} source="Fonte: relatório de operações, 2026.">
      <Bullets items={['Malha Sul com duas rotas novas', 'Armazém de Betim em dois turnos', 'Onze contratos anuais', 'Frota própria na rota Sul', 'Roteirização diária', 'Meta de prazo batida']} />
    </Content>
    <Content title="Quatro indicadores fecharam acima da meta do ano" kicker="Indicadores" lead={lead} source="Fonte: demonstrações de 2026." align="bottom">
      <Stats items={['R$ 52,4 mi', 'R$ 18,6 mi', '96,3%', '2,8 dias'].map(stat)} />
    </Content>
    <Content title="Quatro colunas de texto" kicker="Estratégia" lead={lead} source="Fonte: plano 2027." align="center">
      <Columns items={['Hoje', 'Em 2027', 'Como', 'Risco'].map((t) => ({ title: t, text: 'Frete avulso responde por 62% da receita da companhia.' }))} />
    </Content>
    <Content title="Cinco passos" kicker="Estratégia" lead={lead} source="Fonte: plano 2027." align="center">
      <Steps items={['Piloto', 'Contrato', 'Expansão', 'Revisão', 'Escala'].map((t) => ({ title: t, text: 'Três clientes na rota Sul no primeiro semestre.' }))} />
    </Content>
    <Content title="Citação longa" kicker="Clientes" lead={lead} source="Fonte: pesquisa de satisfação." align="center">
      <Quote text="Pela primeira vez fechamos o ano sem um único atraso na rota de Porto Alegre, e isso mudou a conversa com os nossos próprios clientes no varejo." author="Helena Prado" role="Diretora de operações, Mercantil Sul" />
    </Content>
    <Content title="Split 2:3 com lista e gráfico" kicker="Receita" source="Fonte: demonstrações de 2026.">
      <Split ratio="2:3" left={<Bullets items={['Malha Sul', 'Armazém de Betim', 'Contratos anuais'].map(item)} />} right={<Graph kind="bar" labels data={chart} />} />
    </Content>
    <Content title="Split com números e tabela" kicker="Regiões" lead={lead}>
      <Split left={<Stats items={['R$ 52,4 mi', '18,6%'].map(stat)} />} right={<DataTable columns={[{ header: 'Região' }, { header: 'Receita', align: 'right' }]} rows={[['Sul', '18,2'], ['Sudeste', '24,9'], ['Nordeste', '9,3'], ['Norte', '4,1']]} />} />
    </Content>
    <Content title="Split com número grande e colunas" kicker="Regiões">
      <Split ratio="2:3" left={<BigNumber value="R$ 52,4 mi" label="de receita líquida no trimestre, a maior da série." />} right={<Columns items={['Hoje', 'Em 2027'].map((t) => ({ title: t, text: 'Frete avulso responde por 62% da receita.' }))} />} />
    </Content>
    <Content title="Gráfico à esquerda e lista" kicker="Receita">
      <Split left={<Graph kind="line" data={chart} />} right={<Bullets items={['Malha Sul', 'Armazém de Betim', 'Contratos anuais']} />} />
    </Content>
    {['Sul', 'Norte'].map((r) => <Section key={r} title={r} />)}
    <Closing title="Obrigado pela atenção de todos" lead={lead} contact="financeiro@aurora.example" />
  </Deck>
));
