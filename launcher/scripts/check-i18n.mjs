import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const srcDir = path.resolve(__dirname, '..', 'src');

function extractLocaleKeys(filePath) {
  const src = fs.readFileSync(filePath, 'utf8');
  const keys = new Set();
  const stack = [];
  for (const rawLine of src.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith('//')) continue;
    const objOpen = /^([a-zA-Z0-9_]+)\s*:\s*\{/.exec(line);
    if (objOpen) {
      stack.push(objOpen[1]);
      continue;
    }
    if (line.startsWith('}')) {
      stack.pop();
      continue;
    }
    const strProp = /^([a-zA-Z0-9_]+)\s*:\s*['"`]/.exec(line);
    if (strProp && !src.slice(0, src.indexOf(rawLine)).endsWith('interface Translations {\r\n')) {
      // ignore interface section
    }
    const kv = /^([a-zA-Z0-9_]+)\s*:\s*['"`]/.exec(line);
    if (kv && !/^([a-zA-Z0-9_]+)\s*:\s*string/.test(line)) {
      keys.add([...stack, kv[1]].join('.'));
    }
  }
  return keys;
}

const ptPath = path.join(srcDir, 'i18n', 'pt-BR.ts');
const enPath = path.join(srcDir, 'i18n', 'en-US.ts');
const ptKeys = extractLocaleKeys(ptPath);
const enKeys = extractLocaleKeys(enPath);

const missingInEn = [...ptKeys].filter((k) => !enKeys.has(k));
const extraInEn = [...enKeys].filter((k) => !ptKeys.has(k));

function walkTsx(dir) {
  const out = [];
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) out.push(...walkTsx(full));
    else if (full.endsWith('.tsx') && !full.endsWith('RoomMode.tsx')) out.push(full);
  }
  return out;
}

const reAccent = /[ãõçáéíóúâêôàÃÕÇÁÉÍÓÚÂÊÔÀ]/;
const untranslatedHits = [];
for (const file of walkTsx(srcDir)) {
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (
      /^\s*\/\//.test(l) ||
      /^\s*\*/.test(l) ||
      /\{\/\*/.test(l) ||
      /^\s*title:\s*`/.test(l) ||
      /\/\/\s*i18n-internal/.test(l) ||
      l.includes('Português (Brasil)')
    ) {
      continue;
    }
    if (!reAccent.test(l)) continue;
    const ctx = lines.slice(Math.max(0, i - 14), i + 2).join(' ');
    if (
      !/tr\(|isEn|lang\s*===|lang\s*!==|enTitle|enSummary|enDesc|labelEn|actionEn|langRef|\ben\b/.test(ctx)
    ) {
      untranslatedHits.push(`${path.relative(srcDir, file)}:${i + 1}: ${l.trim().slice(0, 120)}`);
    }
  }
}

console.log(`PT_KEYS=${ptKeys.size} EN_KEYS=${enKeys.size}`);
console.log(`MISSING_IN_EN=${missingInEn.length}`);
if (missingInEn.length) console.log('Missing:', missingInEn);
console.log(`EXTRA_IN_EN=${extraInEn.length}`);
if (extraInEn.length) console.log('Extra:', extraInEn);
console.log(`UNTRANSLATED_TSX_HITS=${untranslatedHits.length}`);
for (const h of untranslatedHits) console.log('  ' + h);

if (process.argv.includes('--strict') && (missingInEn.length || extraInEn.length || untranslatedHits.length)) {
  process.exit(1);
}
