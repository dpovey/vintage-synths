// Every place where two wires cross without touching, for reading against the original drawing: a missing joint looks just like one of these.

const c = await import(`../${process.argv[2]}/circuits.js`);
for (const [k, s] of Object.entries(c)) {
  const seg = s.lines.flatMap((l, i) => l.slice(1).map((b, j) => [l[j], b, s.lineNets[i]]));
  for (const [a, b, n] of seg) for (const [e, f, m] of seg) if (a[1] === b[1] && e[0] === f[0]) {
    const x = e[0], y = a[1]; if ((x - a[0]) * (x - b[0]) < 0 && (y - e[1]) * (y - f[1]) < 0 && n !== m) console.log(k, `${x},${y}:`, n, 'over', m);
  }
}
