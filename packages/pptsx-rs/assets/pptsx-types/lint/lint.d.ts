import type { DeckDefinition, RenderOptions, Severity, SizeSpec, Theme } from '../core/types.ts';
import type { LintRule } from './rule.ts';
/**
 * M16-5: `pptsx lint` — carrega e resolve o deck (sem gravar nada) e aponta o que vai dar trabalho:
 * props da 0.x (erro desde a 1.0, com a troca), CSS sem de/para, `lineHeight` numérico alto (o Keynote desce a 1ª linha),
 * `fr` solto em grid, cores fora do tema e erro de estrutura. Mensagens para LLM, como os diagnósticos.
 */
export type LintCode = 'structure' | 'legacy-prop' | 'css-not-emitted' | 'keynote-line-height' | 'grid-fr' | 'off-theme-color'
    /** pptsx-rs (info): `display="flex"` no Slide; fonte da marca sem `embedFonts`; corpo abaixo do mínimo do `target`; slide quase vazio; gráfico apertado. */
    | 'slide-display-flex' | 'font-not-embedded' | 'text-small' | 'slide-sparse' | 'chart-cramped';
export interface LintFinding {
    readonly severity: Severity;
    /** Os da engine (LintCode) ou o `id` de uma regra externa (M17). */
    readonly code: LintCode | (string & {});
    /** Ausente quando vale para todos os tamanhos. */
    readonly size?: string;
    /** Base 1; 0 = o deck inteiro (estrutura do Deck, achado de `checkDeck` sem slide). */
    readonly slide: number;
    readonly path: string;
    readonly message: string;
    /**
     * 'ds': o achado é do design system e não de quem escreve o deck (cor dos tokens do DS que não coube
     * nos slots do tema, nó de dentro de um componente do DS). Fica fora do resumo em texto e da contagem;
     * o `--json` traz com este marcador e o `--verbose` mostra no texto.
     */
    readonly origin?: 'ds';
}
export interface LintOptions {
    readonly sizes: readonly SizeSpec[];
    readonly baseDir: string;
    readonly theme?: Theme;
    readonly render?: Omit<RenderOptions, 'sizes' | 'preview' | 'includePositioned' | 'baseDir' | 'theme'>;
    /** M17: regras externas (config, DS), rodadas depois das da engine em cada tamanho. */
    readonly rules?: readonly LintRule[];
    /** M17: códigos que não saem (da engine ou de regras externas). */
    readonly disable?: readonly string[];
}
export declare const lintDeck: (deck: DeckDefinition, options: LintOptions) => Promise<readonly LintFinding[]>;
/** O path passa por um componente (um segmento que não é primitiva, ex.: `Risks`). */
export declare const isInsideComponent: (path: string) => boolean;
export declare const lintSummaryOf: (findings: readonly LintFinding[]) => string;
