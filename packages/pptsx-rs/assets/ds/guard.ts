/**
 * Confere as props antes de desenhar: um nome trocado (`titel`) ou uma prop que falta vira um erro que
 * diz o componente, a prop e o conserto, em vez de um slide vazio ou de um erro de dentro do DS.
 */
import type { Child } from 'pptsx';

const MAX_TYPO_DISTANCE = 2;

/** Leitura de índice que o editor aceita com `noUncheckedIndexedAccess`. */
const at = (row: readonly number[], i: number): number => row[i] ?? 0;

const distance = (a: string, b: string): number => {
  let row = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i += 1) {
    const next = [i];
    for (let j = 1; j <= b.length; j += 1) {
      next.push(Math.min(at(next, j - 1) + 1, at(row, j) + 1, at(row, j - 1) + (a[i - 1] === b[j - 1] ? 0 : 1)));
    }
    row = next;
  }
  return at(row, b.length);
};

const nearest = (name: string, known: readonly string[]): string | undefined => {
  const best = known.map((k) => ({ k, d: distance(name.toLowerCase(), k.toLowerCase()) })).sort((x, y) => x.d - y.d)[0];
  return best !== undefined && best.d <= MAX_TYPO_DISTANCE ? best.k : undefined;
};

const listOf = (names: readonly string[]) => names.map((n) => `\`${n}\``).join(', ');

/** O `View` com as props conferidas: `required` e `optional` são os nomes que o componente aceita. */
export const guard =
  <P,>(component: string, required: readonly (keyof P & string)[], optional: readonly (keyof P & string)[], View: (props: P) => Child) =>
  (props: P): Child => {
    const known: readonly string[] = [...required, ...optional];
    const given = props as Readonly<Record<string, unknown>>;
    const unknown = Object.keys(given).find((key) => !known.includes(key));
    if (unknown !== undefined) {
      const hint = nearest(unknown, known);
      throw new Error(`<${component}>: a prop \`${unknown}\` não existe.${hint === undefined ? '' : ` Você quis dizer \`${hint}\`?`} Props de <${component}>: ${listOf(known)}.`);
    }
    const missing = required.find((key) => given[key] === undefined || given[key] === null);
    if (missing !== undefined) {
      throw new Error(`<${component}>: falta a prop \`${missing}\`. Props de <${component}>: ${listOf(known)}.`);
    }
    return View(props);
  };

/** Uma lista com tamanho que o desenho aguenta: fora disso, o erro diz quantos itens cabem. */
export const sized = <T,>(component: string, prop: string, items: readonly T[], max: number): readonly T[] => {
  if (!Array.isArray(items)) {
    throw new Error(`<${component}>: \`${prop}\` é uma lista (\`${prop}={[…]}\`).`);
  }
  if (items.length === 0 || items.length > max) {
    throw new Error(`<${component}>: \`${prop}\` tem ${items.length} itens e o componente desenha de 1 a ${max}. Divida em dois slides ou corte a lista.`);
  }
  return items;
};
