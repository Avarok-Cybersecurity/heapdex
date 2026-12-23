// Generates the heapdex mark: a 4-ary heap. The top item (accent) sits above its four children,
// and a row of index cells underneath stands for the dense position index that finds any item in
// one step. Colours come from assets/palette.json (SSOT).
// Usage: node scripts/brand-mark.mjs   (writes assets/mark.svg and assets/mark-ondark.svg)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const ASSETS = new URL('../assets/', import.meta.url);
const STROKE = 4;
const TOP = { x: 32, y: 11, r: 8 };
const CHILDREN = [8, 24, 40, 56].map((x) => ({ x, y: 35, r: 5.5 }));
const CELLS = [6, 20, 34, 48].map((x) => ({ x, y: 50, w: 10, h: 9 }));
const LIT_CELL = 1;

export function markBody(colors) {
  const lines = CHILDREN.map(
    (c) => `<line x1="${TOP.x}" y1="${TOP.y}" x2="${c.x}" y2="${c.y}" stroke="${colors.heap}" stroke-width="${STROKE}" stroke-linecap="round"/>`,
  );
  const dots = CHILDREN.map((c) => `<circle cx="${c.x}" cy="${c.y}" r="${c.r}" fill="${colors.heap}"/>`);
  const cells = CELLS.map(
    (c, i) => `<rect x="${c.x}" y="${c.y}" width="${c.w}" height="${c.h}" rx="2" fill="${i === LIT_CELL ? colors.top : colors.heap}"/>`,
  );
  const top = `<circle cx="${TOP.x}" cy="${TOP.y}" r="${TOP.r}" fill="${colors.top}"/>`;
  return [...lines, ...dots, ...cells, top].join('\n  ');
}

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('palette.json', ASSETS), 'utf8'));
}

function markSvg(colors, name) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colors)}
</svg>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const p = loadPalette();
  writeFileSync(new URL('mark.svg', ASSETS), markSvg(p.mark.light, p.name));
  writeFileSync(new URL('mark-ondark.svg', ASSETS), markSvg(p.mark.dark, p.name));
  console.log('wrote assets/mark.svg, assets/mark-ondark.svg');
}
