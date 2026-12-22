import { toHexColor } from 'pptsx';
import { AA_LARGE, contrastOf } from '@pptsx/ds-kit';

/** O que uma marca troca no DS neutro. Tudo opcional: sem nada, papel branco, tinta quase preta e um azul. */
export interface BrandInput {
  /** Cor de destaque, em hex (`'#E30613'`). Padrão: azul no modo claro, âmbar no escuro. */
  readonly accent?: string;
  /** `'light'` (padrão) ou `'dark'` (grafite com texto claro). */
  readonly mode?: 'light' | 'dark';
  /** Nome da organização: aparece na capa e no cabeçalho dos slides de conteúdo. */
  readonly org?: string;
  /** Família da fonte (precisa estar no sistema ou em `fonts` da config). Padrão: a do motor (Arial). */
  readonly font?: string;
}

// `type` e não `interface`: assim os tokens cabem onde o kit pede um registro (`createDs({ tokens })`).
export type Tokens = {
  readonly mode: 'light' | 'dark';
  readonly org?: string;
  readonly font?: string;
  readonly color: {
    readonly paper: string;
    readonly ink: string;
    readonly dim: string;
    readonly line: string;
    readonly soft: string;
    /** Um cinza médio: a terceira série de um gráfico, que precisa se ver sem competir com o destaque. */
    readonly mute: string;
    readonly accent: string;
    /** O destaque quando é texto: a cor da marca se ela se lê sobre o papel; senão, a tinta. */
    readonly accentText: string;
    /** Fundo e texto do slide de seção: sempre escuro (no modo escuro, mais fundo que o papel), para um pedido de "fundo escuro" valer no deck todo. */
    readonly inverse: string;
    readonly onInverse: string;
    readonly onInverseDim: string;
  };
};

const LIGHT = { paper: '#FFFFFF', ink: '#111418', dim: '#5B6470', line: '#D5D9DF', soft: '#F3F5F7', mute: '#9AA1AC', accent: '#1F4FD8', inverse: '#111418', onInverse: '#FFFFFF', onInverseDim: '#A3A9B3' };
const DARK = { paper: '#16181C', ink: '#F3F4F6', dim: '#A3A9B3', line: '#353A43', soft: '#1F2228', mute: '#6B7280', accent: '#FFB020', inverse: '#0B0C0E', onInverse: '#F3F4F6', onInverseDim: '#A3A9B3' };

const accentOf = (accent: string | undefined, fallback: string): string => {
  if (accent === undefined) return fallback;
  try {
    return toHexColor(accent);
  } catch {
    throw new Error(`brand({ accent }): "${accent}" não é uma cor. Use um hex, como '#E30613'.`);
  }
};

/** Os tokens de uma marca. Um destaque claro demais para ser texto (amarelo sobre branco) só pinta formas. */
export const tokensOf = (input: BrandInput = {}): Tokens => {
  if (input.mode !== undefined && input.mode !== 'light' && input.mode !== 'dark') {
    throw new Error(`brand({ mode }): "${input.mode}" não existe. Use 'light' ou 'dark'.`);
  }
  const mode = input.mode ?? 'light';
  const base = mode === 'dark' ? DARK : LIGHT;
  const accent = accentOf(input.accent, base.accent);
  const accentText = contrastOf(accent, base.paper) >= AA_LARGE ? accent : base.ink;
  return { mode, ...(input.org === undefined ? {} : { org: input.org }), ...(input.font === undefined ? {} : { font: input.font }), color: { ...base, accent, accentText } };
};

/** Um tamanho em pt pensado para o slide de 720 pt de largura; no `wide` (960 pt) cresce na mesma proporção. */
export const s = (n: number) => ({ base: n, wide: Math.round((n * 4) / 3) });
