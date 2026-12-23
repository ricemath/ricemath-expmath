// Central publishing operates only on the exact artifacts that passed platform replay.
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';

export function requiredSecrets(env) {
  const names = ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD', 'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'];
  const missing = names.filter(name => !env[name]?.trim());
  if (missing.length) throw new Error(`Maven Central secrets are not set: ${missing.join(', ')}`);
}

export async function alreadyPublished(version, fetcher = fetch) {
  const response = await fetcher(`https://repo1.maven.org/maven2/com/ricemath/ricemath-expmath/${version}/ricemath-expmath-${version}.pom`, { method: 'HEAD' });
  if (response.status === 200) return true;
  if (response.status === 404) return false;
  throw new Error(`Maven Central version check failed: HTTP ${response.status}`);
}

function run(command, args, input) {
  const result = spawnSync(command, args, { input, encoding: 'utf8', stdio: ['pipe', 'pipe', 'pipe'] });
  // Do not print subprocess output: signing diagnostics may contain key identities.
  if (result.error || result.status !== 0) throw new Error(`${command} failed while preparing the signed Central bundle`);
}

export async function publish({ env = process.env, fetcher = fetch } = {}) {
  if (env.GITHUB_EVENT_NAME !== 'push' || env.GITHUB_REF_TYPE !== 'tag' || !env.GITHUB_REF?.startsWith('refs/tags/v')) {
    throw new Error('Maven Central publishing requires a push of a v* tag');
  }
  const pom = readFileSync('java/pom.xml', 'utf8');
  const version = pom.match(/<version>([^<]+)<\/version>/)?.[1];
  const cargo = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)?.[1];
  if (!version || version !== cargo || env.GITHUB_REF !== `refs/tags/v${version}`) throw new Error('Tag, POM and Cargo versions must agree');
  if (await alreadyPublished(version, fetcher)) {
    console.log(`Maven Central already has ${version}; nothing to publish`);
    return;
  }
  requiredSecrets(env);
  const directory = resolve('target/maven-central/com/ricemath/ricemath-expmath', version);
  mkdirSync(directory, { recursive: true });
  const home = resolve(env.RUNNER_TEMP, 'expmath-gnupg');
  mkdirSync(home, { mode: 0o700 });
  const gpg = ['--homedir', home, '--batch', '--yes'];
  try {
    run('gpg', [...gpg, '--import'], env.MAVEN_GPG_PRIVATE_KEY);
    const prefix = `ricemath-expmath-${version}`;
    const files = [`${prefix}.pom`, `${prefix}.jar`, `${prefix}-sources.jar`, `${prefix}-javadoc.jar`];
    for (const file of files) {
      const bytes = readFileSync(join('dist', file));
      const path = join(directory, file);
      writeFileSync(path, bytes);
      run('gpg', [...gpg, '--pinentry-mode', 'loopback', '--passphrase-fd', '0', '--armor', '--detach-sign', '--output', `${path}.asc`, path], `${env.MAVEN_GPG_PASSPHRASE}\n`);
      for (const algorithm of ['md5', 'sha1', 'sha256', 'sha512']) {
        writeFileSync(`${path}.${algorithm}`, createHash(algorithm).update(bytes).digest('hex'));
      }
    }
    const bundle = resolve('target/maven-central.zip');
    run('jar', ['--create', '--no-manifest', '--file', bundle, '-C', resolve('target/maven-central'), '.']);
    const authorization = `Bearer ${Buffer.from(`${env.MAVEN_CENTRAL_USERNAME}:${env.MAVEN_CENTRAL_PASSWORD}`).toString('base64')}`;
    const form = new FormData();
    form.append('bundle', new Blob([readFileSync(bundle)], { type: 'application/zip' }), 'bundle.zip');
    const response = await fetcher('https://central.sonatype.com/api/v1/publisher/upload?publishingType=AUTOMATIC', {
      method: 'POST', headers: { Authorization: authorization }, body: form,
    });
    if (!response.ok) throw new Error(`Maven Central upload failed: HTTP ${response.status}`);
    const id = (await response.text()).trim();
    for (let attempt = 0; attempt < 90; attempt++) {
      const status = await fetcher(`https://central.sonatype.com/api/v1/publisher/status?id=${encodeURIComponent(id)}`, {
        method: 'POST', headers: { Authorization: authorization },
      });
      if (!status.ok) throw new Error(`Maven Central status failed: HTTP ${status.status}`);
      const result = await status.json();
      if (result.deploymentState === 'PUBLISHED') { console.log(`Published ${version} to Maven Central`); return; }
      if (result.deploymentState === 'FAILED') throw new Error('Maven Central rejected the deployment; inspect its validation report in the publisher portal');
      await new Promise(done => setTimeout(done, 20000));
    }
    throw new Error('Maven Central publication did not complete within 30 minutes; inspect the publisher portal before retrying');
  } finally {
    // Delete only this job's ephemeral signing directory, including its agent sockets.
    const { rmSync } = await import('node:fs');
    run('gpgconf', ['--homedir', home, '--kill', 'gpg-agent']);
    rmSync(home, { recursive: true, force: true });
  }
}

if (process.argv[2] === '--publish') {
  publish().catch(error => { console.error(error.message); process.exitCode = 1; });
}
