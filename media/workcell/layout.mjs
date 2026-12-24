export function layout(s) {
  const valid = (condition, message) => {
    if (!condition) throw Error(message);
  };
  const copy = (x) => typeof x === "string" && x.trim().length > 0;
  valid(
    Array.isArray(s.hook) &&
      s.hook.length === 2 &&
      [
        ...s.hook,
        s.product,
        s.unit,
        s.scope,
        s.detail,
        s.summary,
        s.command,
        s.invitation,
        s.url,
      ].every(copy),
    "Missing copy",
  );
  valid(
    Array.isArray(s.sources) && s.sources.length && s.sources.every(copy),
    "Missing evidence",
  );
  valid(
    Array.isArray(s.groups) && s.groups.length >= 2 && s.groups.length <= 4,
    "Use 2–4 groups",
  );
  valid(
    s.groups.every(
      (g) =>
        copy(g.label) &&
        Number.isInteger(g.count) &&
        g.count > 0 &&
        typeof g.highlight === "boolean",
    ),
    "Invalid group",
  );
  const n = s.groups.reduce((a, g) => a + g.count, 0);
  valid(
    n === s.total && n >= 12 && n <= 800,
    "Total must equal 12–800 individual results",
  );
  const f = s.focus;
  valid(
    Number.isInteger(f.group) &&
      Number.isInteger(f.offset) &&
      f.offset >= 0 &&
      f.offset < s.groups[f.group]?.count,
    "Invalid focus tile",
  );
  valid(
    [f.title, f.context, f.axis].every(copy) &&
      Array.isArray(f.rows) &&
      f.rows.length >= 2 &&
      f.rows.length <= 4 &&
      f.rows.every(
        (r) =>
          Array.isArray(r) &&
          r.length === 2 &&
          copy(r[0]) &&
          copy(r[1]) &&
          /^\d+(\.\d+)?$/.test(r[1]) &&
          Number(r[1]) > 0 &&
          Number.isFinite(+r[1]),
      ),
    "Invalid chart",
  );
  const cols = Math.round(Math.sqrt((n * 16) / 9)),
    rows = Math.ceil(n / cols);
  const step = Math.min(1800 / cols, 966 / rows);
  const width = 1720 / s.groups.length;
  const pitch = Math.min(
    155,
    ...s.groups.map((g) => {
      const c = Math.ceil(Math.sqrt((g.count * (width - 50)) / 495));
      return Math.min((width - 50) / c, 495 / Math.ceil(g.count / c));
    }),
  );
  const tiles = [];
  s.groups.forEach((g, j) => {
    const count = Math.min(g.count, Math.floor((width - 50) / pitch));
    for (let k = 0; k < g.count; k++) {
      const id = tiles.length;
      tiles.push({
        id,
        group: j,
        focus: f.group === j && f.offset === k,
        tx: 100 + (j + 0.5) * width + ((k % count) - (count - 1) / 2) * pitch,
        ty: 364 + (Math.floor(k / count) + 0.5) * pitch,
      });
    }
  });
  let seed = 193;
  const random = () =>
    (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  for (let i = n - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [tiles[i], tiles[j]] = [tiles[j], tiles[i]];
  }
  tiles.forEach((p, i) =>
    Object.assign(p, {
      x: 960 + ((i % cols) - (cols - 1) / 2) * step,
      y: 540 + (Math.floor(i / cols) - (rows - 1) / 2) * step,
      spin: random() - 0.5,
      lag: random(),
    }),
  );
  return {
    tiles,
    step,
    pitch,
    width,
    selected: tiles.find((p) => p.focus),
    wins: s.groups.filter((g) => g.highlight).reduce((a, g) => a + g.count, 0),
  };
}
