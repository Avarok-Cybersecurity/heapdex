// Speed against the last release at many sizes around the points where a hash table doubles.
// Each cell measures both in turn in one process, in --reps processes, and the median ratio counts.
// The control measures the release against itself: how far its ratios are from 1 is the noise.
// Usage: node bench/sweep.mjs --n <n,n,...> --reps <n> --samples <n> --out <file.jsonl>
//        [--workloads <w,...>]
import { execFileSync } from 'node:child_process';
import { appendFileSync } from 'node:fs';
import os from 'node:os';
import { parseArgs } from 'node:util';

const text = { type: 'string' };
const { values } = parseArgs({ options: { n: text, reps: text, samples: text, out: text, workloads: text } });
for (const name of ['n', 'reps', 'samples', 'out']) if (values[name] === undefined) throw new Error(`--${name} is required`);
const root = new URL('..', import.meta.url).pathname;
const bin = `${root}bench/target/release/heapdex-bench`;
execFileSync('cargo', ['build', '--release', '--manifest-path', `${root}bench/Cargo.toml`], { stdio: 'inherit' });
const sh = (cmd, args) => execFileSync(cmd, args, { encoding: 'utf8' }).trim();
const machine = { cpu: os.cpus()[0].model, cores: os.cpus().length, os: `${os.type()} ${os.arch()}`, rustc: sh('rustc', ['--version']) };
const wanted = values.workloads?.split(',');
const cells = sh(bin, ['list', values.n]).split('\n').map((line) => line.split(' '))
  .filter(([, contender, workload]) => contender === 'heapdex' && (wanted === undefined || wanted.includes(workload)))
  .map(([family, , workload, n]) => ({ family, workload, n: Number(n) }));
// A small cell is over in microseconds: it gets as many samples as 200,000 elements take.
const samplesAt = (n) => String(Math.max(Number(values.samples), Math.ceil(200_000 / n)));

const ratios = new Map();
for (let rep = 1; rep <= Number(values.reps); rep++) {
  for (const { family, workload, n } of cells) {
    for (const against of ['heapdex', 'heapdex-released']) {
      const record = { ...JSON.parse(sh(bin, ['pair', family, against, 'heapdex-released', workload, String(n), samplesAt(n)])), rep, ...machine };
      appendFileSync(values.out, `${JSON.stringify(record)}\n`);
      const key = `${family} ${workload} ${n} ${against}`;
      ratios.set(key, [...(ratios.get(key) ?? []), record.nsB / record.nsA]);
    }
  }
}

const median = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1];
const mean = (xs) => Math.exp(xs.reduce((sum, x) => sum + Math.log(x), 0) / xs.length);
const sizes = [...new Set(cells.map((c) => c.n))];
const rows = [...new Map(cells.map((c) => [`${c.family} ${c.workload}`, c])).keys()];
const of = (row, n, against) => median(ratios.get(`${row} ${n} ${against}`));
console.log(`${machine.cpu}, ${machine.cores} CPUs, ${machine.os}, ${machine.rustc}. Above 1, this tree is faster than the last release; median of ${values.reps} processes.\n`);
console.log(`| queue and workload | ${sizes.map((n) => n.toLocaleString('en-US')).join(' | ')} |\n|---|${sizes.map(() => '---:|').join('')}`);
for (const row of rows) console.log(`| ${row} | ${sizes.map((n) => { const r = of(row, n, 'heapdex').toFixed(2); return r < 0.95 ? `**${r}**` : r; }).join(' | ')} |`);
for (const [label, against] of [['this tree', 'heapdex'], ['control, the release against itself', 'heapdex-released']]) {
  const all = rows.flatMap((row) => sizes.map((n) => of(row, n, against)));
  console.log(`\n${label}: geometric mean ${mean(all).toFixed(3)}, lowest ${Math.min(...all).toFixed(2)}, highest ${Math.max(...all).toFixed(2)}, below 0.95: ${all.filter((r) => r < 0.95).length} of ${all.length}`);
}
