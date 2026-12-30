// One sound for the whole page, so two clips can't play at once. Nothing is fetched until somebody asks to hear it.
const sound = new Audio();
const said = document.getElementById("said");
const hero = document.querySelector(".hero") || document.createElement("div"); // a synth's own page has none
const keys = new Map([...hero.querySelectorAll("[data-note]")].map(k => [+k.dataset.note, k]));
let on = null; // the player that is sounding
let frame = 0; // the next one of light()

const choice = p => p.querySelector("select").selectedOptions[0];

function stop() {
  sound.pause();
  cancelAnimationFrame(frame);
  if (!on) return;
  on.classList.remove("on", "waiting");
  on.style.removeProperty("--at");
  on.querySelector(".play").setAttribute("aria-label", "Play " + on.dataset.name);
  on = null;
  for (const k of keys.values()) k.style.opacity = 0;
}

function play(p) {
  stop();
  document.querySelector("#play iframe")?.contentWindow.synth?.audio?.suspend(); // until its panel is touched again
  on = p;
  p.notes = JSON.parse(choice(p).dataset.notes || "[]");
  p.classList.remove("failed");
  p.classList.add("on", "waiting");
  p.querySelector(".play").setAttribute("aria-label", "Stop " + p.dataset.name);
  said.textContent = "";
  sound.src = choice(p).value;
  sound.play().catch(e => { if (e.name !== "AbortError" && on === p) failed(); });
}

function failed() {
  const p = on;
  stop();
  p.classList.add("failed");
  said.textContent = "That clip didn’t load. Check your connection, then press play again.";
}

// Lights the keys of the first picture from the notes the clip was recorded with: harder is brighter, pressure turns amber to magenta.
function light() {
  if (!on) return;
  const t = sound.currentTime;
  on.style.setProperty("--at", sound.duration ? t / sound.duration : 0);
  if (hero.contains(on)) {
    const lit = new Map();
    for (const [n, from, to, hard, p0, p1] of on.notes)
      if (t >= from && t < to + .25)
        lit.set(n, [t < to ? .55 + .45 * hard / 127 : .5 * (1 - (t - to) / .25), (p0 + (p1 - p0) * Math.min(1, (t - from) / (to - from))) / 127]);
    for (const [n, k] of keys) {
      const [glow, press] = lit.get(n) || [0, 0];
      k.style.opacity = glow;
      if (glow) k.style.setProperty("--press", Math.round(press * 100) + "%");
    }
  }
  frame = requestAnimationFrame(light);
}

sound.addEventListener("playing", () => {
  if (!on) return;
  on.classList.remove("waiting");
  cancelAnimationFrame(frame); // it also plays again after waiting for the network
  light();
});
sound.addEventListener("ended", stop);
sound.addEventListener("error", () => { if (on) failed(); });

const shown = hero.querySelector(".keys b");
function name() { if (shown) shown.textContent = choice(hero).textContent; }

for (const p of document.querySelectorAll(".player")) {
  const list = p.querySelector("select");
  p.querySelector(".play").addEventListener("click", () => on === p ? stop() : play(p));
  list.addEventListener("change", () => { if (hero.contains(p)) name(); play(p); });
  for (const b of p.querySelectorAll(".step"))
    b.addEventListener("click", () => {
      list.selectedIndex = (list.selectedIndex + +b.dataset.step + list.length) % list.length;
      list.dispatchEvent(new Event("change"));
    });
}
name(); // a browser may have kept the choice from the last visit

// On a synth's own page: its panel takes the place of its picture. A phone has too little room for that, and follows the link.
const here = document.getElementById("play");
here?.querySelector("a")?.addEventListener("click", e => {
  if (e.metaKey || e.ctrlKey || e.shiftKey || matchMedia("(pointer: coarse)").matches) return;
  e.preventDefault();
  stop();
  const f = document.createElement("iframe");
  f.title = here.dataset.name;
  f.allow = "autoplay; midi";
  f.src = here.dataset.inside;
  f.onload = () => f.focus({preventScroll: true});
  here.replaceChildren(f);
  document.getElementById("hint").hidden = false;
});
