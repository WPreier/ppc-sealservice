// Browser-Prüfungen des Portals (docs/portal-plan.md, Abschnitt 9.1).
// Aufruf: node pruefen.mjs ../dist   (vorher: cargo run -p portal-build)
//
// 1. HTML-Prüfung aller Seiten mit html-validate (Regeln: recommended + a11y).
// 2. Lokaler Server mit denselben Sicherheitsköpfen wie sedat (CSP aus deploy/sedat/sedat.toml).
// 3. Jede Seite in hell und dunkel: keine CSP-Verletzung, keine Konsolenfehler,
//    axe-core ohne Verstöße gegen WCAG 2.0/2.1/2.2 A und AA, kein waagrechtes Scrollen bei 320 px.
// 4. Tastatur: erster Tab-Schritt ist „Zum Inhalt springen“, Enter springt zu #inhalt.
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { chromium } from 'playwright';
import { HtmlValidate, FileSystemConfigLoader } from 'html-validate';

const require = createRequire(import.meta.url);
const dist = path.resolve(process.argv[2] ?? '../dist');
const repo = path.resolve(path.dirname(new URL(import.meta.url).pathname), '../..');
const fehler = [];
const melde = (text) => { fehler.push(text); console.error('FEHLER: ' + text); };

// Alle HTML-Dateien
const dateien = [];
(function sammeln(d) {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (e.isDirectory()) sammeln(p);
    else if (e.name.endsWith('.html')) dateien.push(p);
  }
})(dist);
if (dateien.length < 20) { console.error(`Nur ${dateien.length} HTML-Dateien in ${dist}; zuerst portal-build ausführen.`); process.exit(2); }

// 1. HTML-Prüfung
const validator = new HtmlValidate(new FileSystemConfigLoader());
for (const d of dateien) {
  const bericht = await validator.validateFile(d);
  for (const r of bericht.results) for (const m of r.messages)
    melde(`${path.relative(dist, d)}:${m.line}:${m.column} html-validate ${m.ruleId}: ${m.message}`);
}
console.log(`HTML-Prüfung: ${dateien.length} Seiten.`);

// 2. Server mit den Köpfen aus der sedat-Konfiguration
const sedat = fs.readFileSync(path.join(repo, 'deploy/sedat/sedat.toml'), 'utf8');
const csp = sedat.match(/name = "Content-Security-Policy", value = "([^"]+)"/)?.[1];
if (!csp) { console.error('CSP nicht in deploy/sedat/sedat.toml gefunden'); process.exit(2); }
const typen = { '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.svg': 'image/svg+xml', '.png': 'image/png', '.txt': 'text/plain; charset=utf-8', '.md': 'text/markdown; charset=utf-8' };
const server = http.createServer((q, a) => {
  let p = decodeURIComponent(new URL(q.url, 'http://x').pathname);
  if (p.includes('..')) { a.writeHead(400); return a.end(); }
  let f = path.join(dist, p);
  if (p.endsWith('/')) f = path.join(f, 'index.html');
  const koepfe = { 'content-security-policy': csp, 'x-content-type-options': 'nosniff', 'referrer-policy': 'no-referrer', 'cross-origin-opener-policy': 'same-origin', 'cross-origin-resource-policy': 'same-origin' };
  if (!fs.existsSync(f) || !fs.statSync(f).isFile()) { a.writeHead(404, koepfe); return a.end('404'); }
  a.writeHead(200, { ...koepfe, 'content-type': typen[path.extname(f)] ?? 'application/octet-stream' });
  a.end(fs.readFileSync(f));
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
const basis = `http://127.0.0.1:${server.address().port}`;
const urls = dateien.map((d) => '/' + path.relative(dist, d).split(path.sep).join('/').replace(/index\.html$/, ''));

// 3. Seiten im Browser
// Seiten gleichzeitig prüfen (mehrere Tabs), sonst dauern 22 Sprachen zu lange
const GLEICHZEITIG = Math.max(2, os.availableParallelism());
async function fuerAlle(liste, pruefung) {
  const rest = [...liste];
  await Promise.all(Array.from({ length: GLEICHZEITIG }, async () => {
    while (rest.length) await pruefung(rest.shift());
  }));
}
const axeQuelle = fs.readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');
const browser = await chromium.launch();
for (const schema of ['light', 'dark']) {
  // Kontext mit echter CSP: Verletzungen und Konsolenfehler sammeln
  const echt = await browser.newContext({ colorScheme: schema });
  // Kontext für axe (Skript muss eingespielt werden; CSP hier umgangen)
  const axe = await browser.newContext({ colorScheme: schema, bypassCSP: true });
  await fuerAlle(urls, async (url) => {
    const s = await echt.newPage();
    s.on('console', (m) => { if (m.type() === 'error') melde(`${url} (${schema}): Konsole: ${m.text()}`); });
    s.on('pageerror', (e) => melde(`${url} (${schema}): ${e.message}`));
    const antwort = await s.goto(basis + url);
    if (antwort.status() !== 200) melde(`${url}: Status ${antwort.status()}`);
    await s.close();

    const p = await axe.newPage();
    await p.goto(basis + url);
    await p.addScriptTag({ content: axeQuelle });
    const ergebnis = await p.evaluate(async () => await window.axe.run(document, {
      runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'] },
    }));
    for (const v of ergebnis.violations)
      melde(`${url} (${schema}): axe ${v.id} (${v.impact}): ${v.help}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
    await p.close();
  });
  await echt.close();
  await axe.close();
}
console.log(`Browser: ${urls.length} Seiten, hell und dunkel, mit axe-core ${require('axe-core/package.json').version}.`);

// Schmale Ansicht (320 px, entspricht 400 % Zoom bei 1280 px): kein waagrechtes Scrollen
const schmal = await browser.newContext({ viewport: { width: 320, height: 640 } });
await fuerAlle(urls, async (url) => {
  const p = await schmal.newPage();
  await p.goto(basis + url);
  const zuBreit = await p.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1);
  // Tabellen dürfen in ihrem eigenen Bereich scrollen (role=region, tabindex=0)
  if (zuBreit) melde(`${url}: waagrechtes Scrollen bei 320 px`);
  // Dasselbe mit aufgeklappter Sprachauswahl
  const auswahl = p.locator('.sprachen summary');
  if (await auswahl.count()) {
    await auswahl.click();
    const offenZuBreit = await p.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1);
    if (offenZuBreit) melde(`${url}: waagrechtes Scrollen bei 320 px mit offener Sprachauswahl`);
  }
  await p.close();
});
await schmal.close();

// 4. Tastatur
const tasten = await browser.newContext();
await fuerAlle(urls.filter((u) => u !== '/'), async (url) => {
  const p = await tasten.newPage();
  await p.goto(basis + url);
  await p.keyboard.press('Tab');
  const erstes = await p.evaluate(() => document.activeElement?.getAttribute('href'));
  if (erstes !== '#inhalt') melde(`${url}: erster Tab-Schritt ist nicht „Zum Inhalt springen“ (${erstes})`);
  const sichtbar = await p.evaluate(() => { const r = document.activeElement.getBoundingClientRect(); return r.top >= 0 && r.height > 0; });
  if (!sichtbar) melde(`${url}: Sprungmarke mit Fokus nicht sichtbar`);
  await p.keyboard.press('Enter');
  const ziel = await p.evaluate(() => document.activeElement?.id);
  if (ziel !== 'inhalt') melde(`${url}: Sprungmarke führt nicht zu #inhalt (${ziel})`);
  await p.close();
});
await tasten.close();
await browser.close();
server.close();

if (fehler.length) { console.error(`\n${fehler.length} Fehler.`); process.exit(1); }
console.log('Alle Browser-Prüfungen bestanden.');
