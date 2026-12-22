/**
 * @pptsx/ds: o design system neutro do pptsx-rs, servido de dentro do binário. Um deck o importa em qualquer
 * pasta, sem `init` nem arquivo ao lado. `brand({ accent, mode, org, font })` devolve os mesmos componentes com
 * os tokens de uma marca; os exports soltos são o `brand()` padrão (claro, azul).
 */
import { createDs, themeOf } from '@pptsx/ds-kit';
import { createBlocks } from './blocks.tsx';
import { GUIDE } from './guide.ts';
import { createLayouts } from './layouts.tsx';
import { tokensOf, type BrandInput } from './tokens.ts';

export const brand = (input: BrandInput = {}) => {
  const tokens = tokensOf(input);
  const theme = themeOf(tokens, { colors: { dark1: 'color.ink', light1: 'color.paper', dark2: 'color.dim', light2: 'color.soft', accent1: 'color.accent' }, ...(tokens.font === undefined ? {} : { fonts: { heading: tokens.font, body: tokens.font } }) });
  const layouts = createLayouts(tokens, theme);
  const blocks = createBlocks(tokens);
  const { Deck, ...slides } = layouts;
  const ds = createDs({ name: '@pptsx/ds', version: '1.0.0', components: [...Object.values(slides), ...Object.values(blocks)], theme, tokens, guide: GUIDE });
  return { ...layouts, ...blocks, tokens, theme, ds };
};

const base = brand();

export const { Deck, Cover, Section, Content, Closing, Bullets, Stats, BigNumber, Columns, Steps, Quote, Split, Graph, DataTable, tokens, theme, ds } = base;
export { defineDeck } from 'pptsx';
export type { BrandInput, Tokens } from './tokens.ts';
export default ds;
