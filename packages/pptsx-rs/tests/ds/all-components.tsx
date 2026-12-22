import { Deck, Cover, Section, Content, Closing, Bullets, Stats, BigNumber, Columns, Steps, Quote, Split, Graph, DataTable, defineDeck } from '@pptsx/ds';

export default defineDeck(() => (
  <Deck>
    <Cover title="Resultados do quarto trimestre" subtitle="Apresentação ao conselho" date="Março de 2026" />
    <Section title="Operação" lead="O que mudou na malha e nos armazéns." />
    <Content title="Três frentes puxaram o trimestre" kicker="Operação">
      <Split ratio="3:2"
        left={<Bullets items={[{ title: 'Malha Sul', text: 'Duas rotas novas entre Curitiba e Porto Alegre reduziram o prazo médio em um dia.' }, { title: 'Armazém de Betim', text: 'A operação em dois turnos dobrou a capacidade de expedição.' }, { title: 'Contratos anuais', text: 'Onze clientes migraram do frete avulso para contrato de doze meses.' }]} />}
        right={<BigNumber value="−1 dia" label="no prazo médio de entrega da região Sul, de 3,8 para 2,8 dias." />} />
    </Content>
    <Content title="Receita cresceu acima do custo" kicker="Indicadores" align="bottom">
      <Stats items={[{ value: 'R$ 52,4 mi', label: 'Receita líquida', note: '+14,2% sobre o T3' }, { value: '18,6%', label: 'Margem operacional', note: '+2,1 pontos' }, { value: '96,3%', label: 'Entregas no prazo', note: 'meta de 95%' }]} />
    </Content>
    <Content title="Quatro trimestres de alta" kicker="Receita" source="Receita líquida, em R$ milhões. Fonte: demonstrações de 2026.">
      <Graph kind="bar" labels yAxis={{ hidden: true }} data={{ categories: ['T1', 'T2', 'T3', 'T4'], series: [{ name: 'Receita', values: [38.2, 41.5, 46.9, 52.4] }] }} />
    </Content>
    <Content title="De frete avulso a contrato" kicker="Estratégia" align="center">
      <Columns items={[{ title: 'Hoje', text: 'Frete avulso responde por 62% da receita.' }, { title: 'Em 2027', text: 'Contratos anuais passam de metade da base.' }, { title: 'Como', text: 'Preço fechado por rota e prazo garantido.' }]} />
    </Content>
    <Content title="O plano em quatro passos" kicker="Estratégia" align="center">
      <Steps items={[{ title: 'Piloto', text: 'Três clientes na rota Sul.' }, { title: 'Contrato', text: 'Modelo anual com preço fechado.' }, { title: 'Expansão', text: 'Sudeste no segundo semestre.' }, { title: 'Revisão', text: 'Margem por rota a cada trimestre.' }]} />
    </Content>
    <Content title="O que os clientes dizem" kicker="Clientes" align="center">
      <Quote text="Pela primeira vez fechamos o ano sem um único atraso na rota de Porto Alegre." author="Helena Prado" role="Diretora de operações, Mercantil Sul" />
    </Content>
    <Content title="Receita e prazo por região" kicker="Regiões">
      <DataTable columns={[{ header: 'Região' }, { header: 'Receita (R$ mi)', align: 'right' }, { header: 'Prazo médio', align: 'right' }]} rows={[['Sul', '18,2', '2,8 dias'], ['Sudeste', '24,9', '2,1 dias'], ['Nordeste', '9,3', '4,4 dias']]} />
    </Content>
    <Closing title="Obrigado" lead="Dúvidas e próximos passos com a diretoria financeira." contact="financeiro@aurora.example" />
  </Deck>
));
