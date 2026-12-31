// All sheets on one page, to look at: node learn/checks/look.mjs bassr81 OUT.html
import { writeFileSync } from 'node:fs';  import { draw } from '../engine/draw.js'; import { readFileSync } from 'node:fs';
const c = await import(`../${process.argv[2]}/circuits.js`), css = readFileSync(new URL('../engine/page.css', import.meta.url), 'utf8');
writeFileSync(process.argv[3], `<meta charset=utf-8><style>${css}\nbody{display:block;max-width:none}.sheet{max-width:none!important}</style>` + Object.entries(c).map(([k, s]) => `<div id=${k} style="display:block;margin:20px;width:max-content;position:relative">${draw(s, k)}</div>`).join(''));
