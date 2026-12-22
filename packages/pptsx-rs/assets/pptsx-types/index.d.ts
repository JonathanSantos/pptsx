import type { DeckDefinition } from './core/types.ts';
export { Deck, Slide, Box, Text, Image, Shape, Span, B, I, Sup, Sub, Chart, Table, Path, Icon, Connector, SlideNumber, Container, defineLayout, defineComponent } from './primitives/index.ts';
export { Fragment } from './jsx/jsx-runtime.ts';
export { resolveDeck, ResolveError } from './resolve/index.ts';
export { render, renderFragment, fragmentSlide, type FragmentOptions, type FragmentResult, type FragmentSlideOptions } from './render.ts';
export { defineDs, type DsManifest } from './ds.ts';
export type { DeckFinding, DeckLintContext, LintContext, LintDeck, LintProps, LintRule, LintSlide, RuleFinding } from './lint/rule.ts';
export { lintDeck, type LintFinding, type LintCode, type LintOptions } from './lint/lint.ts';
export { COMPONENT_META } from './core/types.ts';
export { isResponsive, mapResponsive, pickResponsive } from './core/responsive.ts';
export { resolveTheme } from './resolve/index.ts';
export { toHexColor } from './resolve/colors.ts';
export { buildOverview, type OverviewItem } from './preview/overview.ts';
export { defaultFontFaces, defaultFontFiles } from './fonts/index.ts';
export { createContext, resolveSize } from './sizes.ts';
export { defineConfig } from './config.ts';
export type { PptsxConfig, TsxSlidesConfig } from './config.ts';
export { createSkillFiles, skillNameOf, writeSkill, type CreateSkillOptions, type SkillDs, type SkillFile } from './skill/index.ts';
/** Identidade tipada: só existe para o arquivo do deck ganhar inferência de ctx. */
export declare const defineDeck: (fn: DeckDefinition) => DeckDefinition;
/**
 * pptsx-rs: lê um CSV ao lado do deck (caminho relativo a quem chama) e devolve uma linha por objeto, com as
 * chaves do cabeçalho. Valores são texto; `numbers: true` converte os que são número (ponto decimal). O
 * separador padrão é a vírgula, ou o ponto e vírgula quando o cabeçalho só tem ele (CSV do Excel em português).
 * Aspas, `""` e quebra de linha dentro do campo valem (RFC 4180).
 */
export declare const readCsv: <Row extends Record<string, string | number | null> = Record<string, string>>(path: string, options?: {
    readonly separator?: string;
    /** Converte os números (célula vazia vira `null`, o dado que falta). */
    readonly numbers?: boolean;
    /** Separador decimal; padrão `,` quando o separador de campo é `;` (Excel em português), senão `.`. */
    readonly decimal?: ',' | '.';
}) => Row[];
/** pptsx-rs: lê um JSON ao lado do deck (caminho relativo a quem chama). */
export declare const readJson: <T = unknown>(path: string) => T;
/**
 * pptsx-rs: o número no formato do Excel (o mesmo dos rótulos de gráfico), com os separadores do idioma:
 * `formatNumber(1234.5, '#,##0.0', 'pt-BR')` → "1.234,5"; `formatNumber(0.38, '0%', ctx.lang)` → "38%".
 * Padrões: `'#,##0'` e `'pt-BR'`. (O `toLocaleString` do motor ignora as opções.)
 */
export declare const formatNumber: (value: number, format?: string, lang?: string) => string;
/** M11: props CSS do autor (camelCase) por primitiva. */
export type * from './core/css-props.ts';
export type { ResolvedNode, ResolvedSlide, ResolvedDeck, ResolvedText, ResolvedBox, ResolvedShape, ResolvedImage, ResolvedChart, ResolvedTable, PositionedNode, PositionedSlide, PositionedDeck, PositionedText, PositionedBox, CssStyle, Rect, } from './core/types.ts';
export type { ContainerBox, ContainerBreakpoint, ContainerQueryProps, ContainerResponsive, ContainerResponsiveValue, Align, ArrowType, ConnectorLabelStyle, ConnectorProps, ConnectorRoute, ConnectorSide, IconProps, LineCap, LineJoin, LineStyle, PathCommand, PathProps, RunFace, SlideNumberFormat, SlideNumberProps, VerticalAlign, AuthorPropsMap, BoxProps, Breakpoint, ChartData, ChartKind, ChartProps, ChartSeries, Child, Children, Color, Component, ContainerProps, DeckContext, DeckDefinition, DeckProps, Diagnostic, DiagnosticCode, FitPolicy, FlexDirection, FlexItemProps, FontFace, FontWeight, ImageFit, ImageProps, LineRun, Justify, Length, PreviewOptions, Pt, RenderOptions, RenderResult, Responsive, ResponsiveProps, ResponsiveValue, Severity, ShapeKind, ShapeProps, SizePresetName, SizeSpec, SlideElement, SlideProps, SlideSize, Spacing, SpanProps, StrokeProps, TableCellContext, TableCellIcon, ComponentMeta, ComponentCatalogCase, ComponentMetaFor, DeckSection, DocumentProperties, LayoutComponent, LayoutDefinition, LayoutOptions, PlaceholderName, Theme, ThemeColorName, ThemeColors, ThemeFonts, TableCellSpec, TableCellValue, CellVerticalAlign, ChartAxis, ChartLabels, ChartLabelPosition, ChartLegendPosition, TableColumn, TableFitPolicy, TableHeaderStyle, TableProps, TextAlign, TextChildren, TextProps, TextRun, TextStyleProps, } from './core/types.ts';
