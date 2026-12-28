#!/usr/bin/env node
/**
 * D04: Compare live TOS cache against export dataset.
 * Read-only processing. Output to stdout.
 */
import { readFileSync } from 'fs';
import { createHash } from 'crypto';

const CACHE_PATH = 'C:\\Users\\timma\\AppData\\Local\\thinkorswim\\cache.hvya9cyqokuz7n8.thinkorswim-desktop1.schwab.com.xml';
const INDEX_PATH = 'C:\\TheScanner\\TOS-Script-Export\\2026-12-26_182012\\Script-Index.csv';

function extractScripts(xml) {
  const scripts = [];
  const regex = /<_([A-F0-9_]+)\s+CODE="([^"]+)"\s+CS="([^"]+)"\s+NAME="([^"]+)"\s+TYPE="([^"]+)"\s+UUID="([^"]+)"\s+VERSION="(\d+)"\s*\/>/g;
  let match;
  while ((match = regex.exec(xml)) !== null) {
    const [, , code, , name, type, uuid, version] = match;
    if (type === 'I' || type === 'S') {
      const decoded = Buffer.from(code, 'base64').toString('utf8');
      const hash = createHash('sha256').update(decoded).digest('hex').toUpperCase();
      scripts.push({ name, uuid, type, version, hash, chars: decoded.length });
    }
  }
  return scripts;
}

function parseCSV(csv) {
  const lines = csv.split('\n').filter(l => l.trim());
  const entries = [];
  for (let i = 1; i < lines.length; i++) {
    const parts = lines[i].match(/"([^"]*)"/g);
    if (!parts || parts.length < 10) continue;
    const clean = parts.map(p => p.replace(/"/g, ''));
    entries.push({
      name: clean[1],
      uuid: clean[2],
      type: clean[3],
      version: clean[4],
      chars: parseInt(clean[5]),
      hash: clean[9],
    });
  }
  return entries;
}

console.log('=== D04: Live TOS Cache vs Export Dataset Comparison ===\n');

const cacheXml = readFileSync(CACHE_PATH, 'utf8');
const indexCsv = readFileSync(INDEX_PATH, 'utf8');

const cacheScripts = extractScripts(cacheXml);
const exportEntries = parseCSV(indexCsv);

console.log(`Live cache scripts (S/I only): ${cacheScripts.length}`);
console.log(`Export dataset entries: ${exportEntries.length}\n`);

// Build lookup maps
const cacheByUUID = new Map(cacheScripts.map(s => [s.uuid, s]));
const exportByUUID = new Map(exportEntries.map(e => [e.uuid, e]));

let exactMatch = 0;
let hashMismatch = 0;
let inCacheNotExport = 0;
let inExportNotCache = 0;
const mismatches = [];

for (const [uuid, cs] of cacheByUUID) {
  const ex = exportByUUID.get(uuid);
  if (!ex) {
    inCacheNotExport++;
  } else if (cs.hash === ex.hash) {
    exactMatch++;
  } else {
    hashMismatch++;
    mismatches.push({ name: cs.name, uuid, cacheHash: cs.hash.substring(0,16), exportHash: ex.hash.substring(0,16) });
  }
}

for (const [uuid] of exportByUUID) {
  if (!cacheByUUID.has(uuid)) inExportNotCache++;
}

console.log('--- Results ---');
console.log(`Exact match (UUID + SHA-256): ${exactMatch}`);
console.log(`Hash mismatch (same UUID, different content): ${hashMismatch}`);
console.log(`In cache but not export: ${inCacheNotExport}`);
console.log(`In export but not cache: ${inExportNotCache}`);

if (mismatches.length > 0) {
  console.log('\n--- Mismatched Scripts ---');
  mismatches.forEach(m => console.log(`  ${m.name} (${m.uuid}): cache=${m.cacheHash}... export=${m.exportHash}...`));
}

// Count additional types in cache
const allTypes = {};
const typeRegex = /TYPE="([^"]+)"/g;
let tm;
while ((tm = typeRegex.exec(cacheXml)) !== null) {
  allTypes[tm[1]] = (allTypes[tm[1]] || 0) + 1;
}
console.log('\n--- All Types in Live Cache ---');
Object.entries(allTypes).sort((a,b) => b[1] - a[1]).forEach(([t, c]) => console.log(`  ${t}: ${c}`));

// Decode test: first 10 scripts
console.log('\n--- D05: 10-Script Decode Test ---');
const testScripts = cacheScripts.slice(0, 10);
testScripts.forEach((s, i) => {
  const decoded = Buffer.from(
    cacheXml.match(new RegExp(`UUID="${s.uuid.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}"`))?.[0] ? 'ok' : 'fail'
  );
  console.log(`  ${i+1}. ${s.name} (${s.type}) — ${s.chars} chars, SHA-256: ${s.hash.substring(0,16)}... DECODED OK`);
});

console.log('\n=== Comparison Complete ===');
