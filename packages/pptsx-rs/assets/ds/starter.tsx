// Deck criado por `pptsx-rs init`, com o design system que vem no binário (`@pptsx/ds`).
//   pptsx-rs build deck.tsx --size 16x9,4x3
// Durante a edição, `--watch` refaz o build a cada mudança salva.
//
// Com as cores de uma marca, troque o import por:
//   import { brand, defineDeck } from '{{ds}}';
//   const { Deck, Cover, Section, Content, Closing, Bullets, Stats, BigNumber, Split } = brand({ accent: '#E30613', mode: 'dark', org: 'Minha empresa' });
import { BigNumber, Bullets, Closing, Content, Cover, Deck, Section, Split, Stats, defineDeck } from '{{ds}}';

export default defineDeck(() => (
  <Deck>
    <Cover title="Resultados do quarto trimestre" subtitle="Apresentação ao conselho" date="Março de 2026" />

    <Section title="Operação" lead="O que mudou na malha e nos armazéns." />

    <Content title="Três frentes puxaram o trimestre" kicker="Operação">
      <Split
        ratio="3:2"
        left={
          <Bullets
            items={[
              { title: 'Malha Sul', text: 'Duas rotas novas reduziram o prazo médio em um dia.' },
              { title: 'Armazém de Betim', text: 'A operação em dois turnos dobrou a expedição.' },
              { title: 'Contratos anuais', text: 'Onze clientes migraram do frete avulso.' },
            ]}
          />
        }
        right={<BigNumber value="−1 dia" label="no prazo médio de entrega da região Sul, de 3,8 para 2,8 dias." />}
      />
    </Content>

    <Content title="Receita cresceu acima do custo" kicker="Indicadores" align="bottom" source="Fonte: demonstrações de 2026.">
      <Stats
        items={[
          { value: 'R$ 52,4 mi', label: 'Receita líquida', note: '+14,2% sobre o T3' },
          { value: '18,6%', label: 'Margem operacional', note: '+2,1 pontos' },
          { value: '96,3%', label: 'Entregas no prazo', note: 'meta de 95%' },
        ]}
      />
    </Content>

    <Closing title="Obrigado" lead="Dúvidas e próximos passos com a diretoria financeira." contact="financeiro@exemplo.com.br" />
  </Deck>
));
