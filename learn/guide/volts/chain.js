// Lesson 8: filters of one to four stages, drawn as many as are asked for.
import { sheet } from '../../engine/sheet.js';
const r = (id, x, y, v, turn) => ({ id, t: 'R', x, y, v, turn }), c = (id, x, y, v, turn) => ({ id, t: 'C', x, y, v, turn }), at = (net, x, y) => ({ net, x, y }), tag = (tag, x, y, side, text = tag) => ({ tag, x, y, side, text });
/** `n` stages, each a resistor and a capacitor, or the two in each other's place; `copied`: with a follower between each two. */
export const chain = (n, high, copied) => {
  const parts = [], wires = [], supplies = []; let x = 4;
  for (let k = 1; k <= n; k++) {
    const R = high ? r(`R${k}`, x + 8, 9, 16e3) : r(`R${k}`, x + 3, 5, 16e3, 'h'), C = high ? c(`C${k}`, x + 3, 5, 10e-9, 'h') : c(`C${k}`, x + 8, 9, 10e-9); parts.push(R, C); supplies.push(at('gnd', x + 8, 11));
    const next = k === n ? x + 11 : copied ? x + 10 : x + 9; wires.push(`${x},5 ${x + 1},5`, `${x + 5},5 ${next},5`, `${x + 8},5 ${x + 8},7`); x = next; if (k < n && copied) { parts.push({ id: `B${k}`, name: 'copier', t: 'B', x: x + 2, y: 5 }); x += 4; }
  }
  return sheet({ parts, wires, supplies, tags: [tag('in', 4, 5, 'l', 'saw'), tag('out', x, 5, 'r')] });
};
