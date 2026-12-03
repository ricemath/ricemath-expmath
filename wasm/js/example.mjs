import { readFile } from 'node:fs/promises';
import { ExpmathError, load } from './expmath.js';

const m = await load(await readFile(process.argv[2]));
const cf = m.f64.cfTerms(2.75, 2);
console.log(`cf: ${cf.n} ${cf.complete} ${cf.terms.join(' ')}`);
const rational = m.f64.bestRational(0.5, 10);
console.log(`rational: ${rational.p}/${rational.q}`);
const pell = m.f32.pell(2n);
console.log(`pell: ${pell.x} ${pell.y}`);
console.log(`pade: ${m.f64.padeEval(0.5, 2, [1, 0.5], [1, -0.5])}`);
try {
  m.f64.pell(4n);
  throw new Error('expected pell to reject a perfect square');
} catch (error) {
  if (!(error instanceof ExpmathError)) throw error;
  console.log(`error: ${error.status} ${error.code} ${error.input}: ${error.reason}`);
}
