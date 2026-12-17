type Day = { inflow: number; short: number; store: number[] };
type Run = { cap: number; rotation: Day[]; deficit: Day[] };
const el = (id: string) => document.getElementById(id)!;

function field(name: string, d: Day, cap: number): string {
  const cells = d.store.map((s, i) => {
    const t = s / cap;
    const color = `rgb(${Math.round(176 - 133 * t)},${Math.round(137 - 29 * t)},${Math.round(80 + 63 * t)})`;
    return `<div class="p" style="background:${color}" title="Paddy ${i + 1}: ${s} units"></div>`;
  }).join("");
  return `<h2>${name}</h2><div>River inflow ${d.inflow}. Dry paddies today: ${d.short}.</div><div class="field">${cells}</div>`;
}

fetch("run.json")
  .then((r) => { if (!r.ok) throw new Error(); return r.json() as Promise<Run>; })
  .then((run) => {
    const slider = el("slider") as HTMLInputElement;
    const draw = () => {
      const i = Number(slider.value);
      el("day").textContent = String(i + 1);
      el("out").innerHTML = field("Fixed rotation", run.rotation[i], run.cap) + field("Driest first", run.deficit[i], run.cap);
    };
    slider.oninput = draw;
    draw();
  })
  .catch(() => { el("out").textContent = "No run.json found. Run the simulator first (see README)."; });
