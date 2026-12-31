// All sheets on one page, to look at: node learn/checks/look.mjs OUT.html
import { writeFileSync } from 'node:fs'; import * as c from '../bassr81/circuits.js'; import { draw } from '../engine/draw.js'; import { readFileSync } from 'node:fs';
const css = readFileSync(new URL('../engine/page.css', import.meta.url), 'utf8');
writeFileSync(process.argv[2], `<meta charset=utf-8><style>${css}</style>` + Object.entries(c).map(([k, s]) => `<div id=${k}>${draw(s, k)}</div>`).join(''));
