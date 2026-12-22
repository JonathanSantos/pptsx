import type { TokenSource } from './tokens.ts';
import { type Component, type ComponentCatalogCase, type ComponentMeta, type DsManifest, type FontFace, type LintRule, type SizeSpec, type Theme } from 'pptsx';
/**
 * `createDs`: monta o `DsManifest` do núcleo a partir das funções dos componentes (o núcleo só guarda os
 * metas; o catálogo precisa das funções, que ficam em `implementations`). O guia junta as partes em
 * markdown; o tema passa pelo `checkTheme` (os avisos ficam em `warnings`).
 */
/** Um caso do catálogo (o do núcleo): nome, props do componente e `fill?`. Fica em `meta.catalog`. */
export type CatalogCase<P = Readonly<Record<string, unknown>>> = ComponentCatalogCase<P>;
export interface DsInput {
    readonly name: string;
    readonly version: string;
    readonly components: readonly Component[];
    readonly theme?: Theme;
    readonly rules?: readonly LintRule[];
    /** Markdown do guia: um texto ou partes (cada uma vira uma seção `##`). */
    readonly guide?: string | readonly GuidePart[];
    readonly schema?: Readonly<Record<string, unknown>>;
    readonly examples?: readonly string[];
    /** Os tokens do DS: as cores deles vão para `colors` do manifesto, e o lint deixa de apontá-las como fora do tema. */
    readonly tokens?: TokenSource;
    /**
     * As fontes da marca: o deck que registra o DS na config as herda (a config vence se registrar a mesma face).
     * Use `file` absoluto, relativo a este módulo: `new URL('../fonts/Inter-Regular.ttf', import.meta.url).pathname`.
     */
    readonly fonts?: readonly FontFace[];
    /** Os tamanhos para que o DS foi desenhado (ex.: `['wide', '4x3']`): valem quando a config não define `sizes`. */
    readonly sizes?: readonly SizeSpec[];
    /** Padrão do DS para `lineBreaks` (`'auto'` quando o time edita os slides no PowerPoint); a config vence. */
    readonly lineBreaks?: 'forced' | 'auto';
    /** Padrão do DS para `embedFonts` (embute as fontes da marca; só o PowerPoint usa); a config vence. */
    readonly embedFonts?: boolean;
    /** O time edita os decks no PowerPoint: liga `lineBreaks: 'auto'` e `embedFonts` onde nada foi dito. */
    readonly editable?: boolean;
    /** Onde os decks do DS são vistos: a régua de corpo mínimo do lint (`text-small`); a config vence. */
    readonly target?: 'projetor' | 'tela' | 'celular';
}
export interface GuidePart {
    readonly title: string;
    readonly markdown: string;
}
export interface Ds extends DsManifest {
    /** Funções dos componentes, na ordem de `components` (o catálogo renderiza com elas). */
    readonly implementations: readonly Component[];
    /** Avisos de montagem (contraste do tema). */
    readonly warnings: readonly string[];
}
export declare const metaOfComponent: (component: Component) => ComponentMeta;
/** Guia em partes → um markdown com uma seção `##` por parte (o `guide` do MCP navega por elas). */
export declare const guideOf: (title: string, parts: readonly GuidePart[]) => string;
/**
 * Schema de props sem ler os tipos: o que os casos do catálogo e os `defaults` mostram (nome, tipo do valor,
 * exemplos; obrigatória = presente em todo caso). Fica no formato do `schema` do núcleo. O pptsx-rs completa
 * com os tipos lidos das interfaces de props (`defineComponent<XProps>`); um `schema` passado ao `createDs` vence.
 */
export declare const schemaFromMeta: (meta: ComponentMeta) => Readonly<Record<string, unknown>>;
/** As seções do guia que os componentes trazem (`meta.guide`): para juntar com partes escritas à mão. */
export declare const componentGuides: (components: readonly Component[]) => readonly GuidePart[];
export declare const createDs: (input: DsInput) => Ds;
