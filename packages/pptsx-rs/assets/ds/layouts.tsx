import { Box, Deck as CoreDeck, Slide, SlideNumber, Text, type Child, type DeckProps as CoreDeckProps, type Theme } from 'pptsx';
import { defineComponent } from '@pptsx/ds-kit';
import { guard } from './guard.ts';
import { s, type Tokens } from './tokens.ts';

/** As props do `Deck` do pptsx (`sections`, `footer`), menos o tema, que é o da marca. Os filhos são os slides: `Cover`, `Section`, `Content`, `Closing` (ou um `Slide` do pptsx). */
export type DeckProps = Omit<CoreDeckProps, 'theme'>;

export interface CoverProps {
  /** O título do deck: até umas 45 letras. */
  readonly title: string;
  /** Uma linha abaixo do título: para quem é, o assunto. */
  readonly subtitle?: string;
  /** Data ou edição, no canto de cima. */
  readonly date?: string;
}

export interface SectionProps {
  /** O nome da parte que começa: até umas 40 letras. */
  readonly title: string;
  /** Uma frase sobre o que vem. */
  readonly lead?: string;
}

export interface ContentProps {
  /** A mensagem do slide, numa frase: até umas 60 letras. */
  readonly title: string;
  /** Rótulo curto no cabeçalho (a seção do deck). */
  readonly kicker?: string;
  /** Uma ou duas frases abaixo do título. */
  readonly lead?: string;
  /** Fonte dos dados, no rodapé. */
  readonly source?: string;
  /** Onde o conteúdo fica na área livre; padrão `'top'`. */
  readonly align?: 'top' | 'center' | 'bottom';
  /** Os blocos do slide: `Bullets`, `Stats`, `BigNumber`, `Columns`, `Steps`, `Quote`, `Split`, `Graph`, `DataTable` ou primitivas do pptsx. */
  readonly children?: Child;
}

export interface ClosingProps {
  /** A última mensagem: até umas 40 letras. */
  readonly title: string;
  /** O que fazer agora, em uma frase. */
  readonly lead?: string;
  /** Contato: e-mail, site ou nome. */
  readonly contact?: string;
}

const JUSTIFY = { top: 'flex-start', center: 'center', bottom: 'flex-end' } as const;

export const createLayouts = (t: Tokens, theme: Theme) => {
  const c = t.color;
  const page = { backgroundColor: c.paper, color: c.ink, padding: s(44), ...(t.font === undefined ? {} : { fontFamily: t.font }) };
  const Rule = ({ color }: { color?: string }) => <Box height={1} backgroundColor={color ?? c.ink} />;

  const Deck = (props: DeckProps) => <CoreDeck {...props} theme={theme} />;

  const Cover = defineComponent<CoverProps>(
    { name: 'Cover', ds: '@pptsx/ds', guide: 'A capa: o título do deck, um subtítulo e a data.', tags: ['slide'], catalog: [{ name: 'capa', props: { title: 'Resultados do quarto trimestre', subtitle: 'Apresentação ao conselho', date: 'Março de 2026' } }] },
    guard<CoverProps>('Cover', ['title'], ['subtitle', 'date'], ({ title, subtitle, date }) => (
      <Slide {...page} justifyContent='space-between'>
        <Box display='flex' justifyContent='space-between' minHeight={s(14)}>
          <Text fontSize={s(12)} fontWeight='bold'>{t.org ?? ''}</Text>
          <Text fontSize={s(12)} color={c.dim}>{date ?? ''}</Text>
        </Box>
        <Box gap={s(18)}>
          <Box width={s(72)} height={s(6)} backgroundColor={c.accent} />
          <Text fontSize={s(54)} fontWeight='bold' lineHeight={1.02} maxWidth='76%'>{title}</Text>
          <Rule />
          <Text fontSize={s(14)} color={c.dim}>{subtitle ?? ''}</Text>
        </Box>
      </Slide>
    )),
  );

  const Section = defineComponent<SectionProps>(
    { name: 'Section', ds: '@pptsx/ds', guide: 'Abre uma parte do deck, em fundo escuro nos dois modos: um título curto e uma frase.', tags: ['slide'], catalog: [{ name: 'secao', props: { title: 'Operação', lead: 'O que mudou na malha e nos armazéns.' } }] },
    guard<SectionProps>('Section', ['title'], ['lead'], ({ title, lead }) => (
      <Slide {...page} backgroundColor={c.inverse} color={c.onInverse} justifyContent='flex-end' gap={s(14)}>
        {t.org === undefined ? null : <Text fontSize={s(12)} fontWeight='bold' marginBottom='auto'>{t.org}</Text>}
        <Box width={s(72)} height={s(6)} backgroundColor={c.accent} />
        <Text fontSize={s(44)} fontWeight='bold' lineHeight={1.05} maxWidth='80%'>{title}</Text>
        <Text fontSize={s(16)} color={c.onInverseDim} lineHeight={1.35} maxWidth='70%'>{lead ?? ''}</Text>
      </Slide>
    )),
  );

  const Content = defineComponent<ContentProps>(
    { name: 'Content', ds: '@pptsx/ds', guide: 'O slide de conteúdo: título que diz a conclusão, e um bloco (ou um `Split` com dois) como filho.', tags: ['slide'], catalog: [{ name: 'conteudo', props: { title: 'Três frentes puxaram o trimestre', kicker: 'Operação', lead: 'A região Sul passou a entregar um dia mais rápido.', source: 'Fonte: relatório de operações, 2026.' } }] },
    guard<ContentProps>('Content', ['title'], ['kicker', 'lead', 'source', 'align', 'children'], ({ title, kicker, lead, source, align, children }) => (
      <Slide {...page} gap={s(18)}>
        <Box gap={s(10)}>
          <Box display='flex' justifyContent='space-between' minHeight={s(13)}>
            <Text fontSize={s(11)} color={c.dim}>{kicker ?? ''}</Text>
            <Text fontSize={s(11)} color={c.dim}>{t.org ?? ''}</Text>
          </Box>
          <Rule />
          <Text fontSize={s(30)} fontWeight='bold' lineHeight={1.1} marginTop={s(8)}>{title}</Text>
          {lead === undefined ? null : <Text fontSize={s(15)} color={c.dim} lineHeight={1.35} maxWidth='82%'>{lead}</Text>}
        </Box>
        <Box flex={1} minHeight={0} justifyContent={JUSTIFY[align ?? 'top']}>{children}</Box>
        <Box display='flex' justifyContent='space-between' alignItems='flex-end'>
          <Text fontSize={s(10)} color={c.dim}>{source ?? ''}</Text>
          <SlideNumber fontSize={s(10)} color={c.dim} />
        </Box>
      </Slide>
    )),
  );

  const Closing = defineComponent<ClosingProps>(
    { name: 'Closing', ds: '@pptsx/ds', guide: 'O último slide: agradecimento ou próximo passo, com um contato.', tags: ['slide'], catalog: [{ name: 'encerramento', props: { title: 'Obrigado', lead: 'Dúvidas e próximos passos com a diretoria financeira.', contact: 'financeiro@aurora.example' } }] },
    guard<ClosingProps>('Closing', ['title'], ['lead', 'contact'], ({ title, lead, contact }) => (
      <Slide {...page} justifyContent='space-between'>
        <Text fontSize={s(12)} fontWeight='bold'>{t.org ?? ''}</Text>
        <Box gap={s(14)}>
          <Text fontSize={s(54)} fontWeight='bold' lineHeight={1.02}>{title}</Text>
          <Text fontSize={s(16)} color={c.dim} lineHeight={1.35} maxWidth='70%'>{lead ?? ''}</Text>
          <Rule />
          <Text fontSize={s(14)} fontWeight='bold' color={c.accentText}>{contact ?? ''}</Text>
        </Box>
      </Slide>
    )),
  );

  return { Deck, Cover, Section, Content, Closing };
};
