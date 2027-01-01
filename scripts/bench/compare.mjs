#!/usr/bin/env node
// A Markdown table of this tree's speed against the last release and priority-queue, from the
// JSON lines bench/drive.mjs wrote. Usage: node scripts/bench/compare.mjs <results.jsonl>
import { cell, fmtNs, fmtRatio, loadRecords, reps } from './data.mjs';

const [file] = process.argv.slice(2);
if (!file) throw new Error('usage: compare.mjs <results.jsonl>');
const { records, machine } = loadRecords([file]);
const others = ['heapdex-released', 'priority-queue'];
const versionOf = (id) => records.find((r) => r.contender === id).version;
const keys = [...new Map(records.map((r) => [`${r.family} ${r.workload} ${r.n}`, r])).values()].sort(
  (a, b) => a.family.localeCompare(b.family) * -1 || a.workload.localeCompare(b.workload) || a.n - b.n,
);
console.log(`Machine: ${machine}. Median of ${reps(records)} processes. A ratio above 1× means this tree is faster.\n`);
console.log(`| queue | workload | n | this tree | ${others.map((id) => `${id} ${versionOf(id)} | ÷ this tree`).join(' | ')} |`);
console.log(`|---|---|---:|---:|${others.map(() => '---:|---:').join('|')}|`);
const logs = Object.fromEntries(others.map((id) => [id, []]));
for (const { family, workload, n } of keys) {
  const ours = cell(records, family, 'heapdex', workload, n);
  const rest = others.map((id) => {
    const theirs = cell(records, family, id, workload, n);
    logs[id].push(Math.log(theirs / ours));
    return `${fmtNs(theirs)} | ${fmtRatio(ours, theirs)}`;
  });
  console.log(`| ${family} | ${workload} | ${n.toLocaleString('en-US')} | ${fmtNs(ours)} | ${rest.join(' | ')} |`);
}
const mean = (xs) => Math.exp(xs.reduce((a, b) => a + b, 0) / xs.length);
console.log(`\nGeometric mean: ${others.map((id) => `${mean(logs[id]).toFixed(2)}× ${id}`).join(', ')}.`);
