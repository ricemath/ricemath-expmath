import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { alreadyPublished, publish, requiredSecrets } from './publish.mjs';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');

function checkWorkflow(text) {
  assert.doesNotMatch(text, /[\x00-\x08\x0b\x0c\x0e-\x1f]/, "workflow contains a control character");
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /workflow_dispatch:/);
  const publish = text.split('\n  publish:\n')[1];
  assert.ok(publish, 'publish job missing');
  assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /needs: replay/);
  assert.match(publish, /node java\/publish.mjs --publish/);
  for (const line of text.split('\n').filter(line => /^\s*-?\s*uses:/.test(line))) {
    assert.match(line, /uses: (actions\/(?:checkout|upload-artifact|download-artifact|setup-java)|dtolnay\/rust-toolchain)@[a-f0-9]{40} # /);
    assert.ok(!line.includes('/.github/workflows/'));
  }
  const c = readFileSync('.github/workflows/c-release.yml', 'utf8');
  // C release rows: baseline only, unique target+os. Windows ARM64 joins maven.yml in a later task.
  const rows = source => [...new Set([...source.matchAll(/- target: (\S+)\n\s+os: (\S+)(?:\n\s+(?:shared|static): \S+)*(?:\n\s+level: (\S+))?/g)]
    .filter(match => (match[3] ?? 'baseline') === 'baseline' && match[1] !== 'aarch64-pc-windows-msvc')
    .map(match => `${match[1]} ${match[2]}`))].sort();
  assert.deepEqual(rows(text.split('\n  package:')[0]), rows(c), 'build runners differ from C release');
  const replay = text.split('\n  replay:\n')[1]?.split('\n  publish:\n')[0];
  assert.ok(replay, 'platform replay missing');
  assert.deepEqual(rows(`\n${replay}`), rows(c), 'replay runners differ from C release');
  assert.match(replay, /BindingTest --replay/);
  assert.match(replay, /PackagingTest/);
  assert.ok(!replay.includes('-Dricemath.expmath.lib='), 'replay must use bundled libraries');
}

test('Given maven.yml, when checked, then publishing is tag-only with pinned actions and matching real runners', () => {
  checkWorkflow(workflow);
  for (const [before, after] of [
    ["github.event_name == 'push'", "github.event_name == 'workflow_dispatch'"],
    ['environment: maven-central', 'environment: other'],
    ['needs: replay', 'needs: build'],
    ['actions/checkout@', 'ricemath/expmath/.github/workflows/build.yml@'],
    ['ubuntu-24.04-arm', 'ubuntu-24.04'],
  ]) assert.throws(() => checkWorkflow(workflow.replace(before, after)));
});

test('Given absent secrets, when a new version publishes, then the error names the missing secrets', () => {
  assert.throws(() => requiredSecrets({}), /Maven Central secrets are not set: MAVEN_CENTRAL_USERNAME/);
  assert.doesNotThrow(() => requiredSecrets(Object.fromEntries(
    ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD', 'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'].map(key => [key, 'value']))));
});

test('Given Central responses, when checking the version, then only 200 skips and only 404 permits upload', async () => {
  assert.equal(await alreadyPublished('0.1.2', async (url, options) => {
    assert.match(url, /\/0\.1\.2\/ricemath-expmath-0\.1\.2.pom$/);
    assert.equal(options.method, 'HEAD');
    return { status: 200 };
  }), true);
  assert.equal(await alreadyPublished('0.1.2', async () => ({ status: 404 })), false);
  await assert.rejects(alreadyPublished('0.1.2', async () => ({ status: 503 })), /HTTP 503/);
});


test('Given an existing version, when the publisher runs, then it returns before requiring secrets or signing', async () => {
  const version = readFileSync('java/pom.xml', 'utf8').match(/<version>([^<]+)<\/version>/)[1];
  const env = { GITHUB_EVENT_NAME: 'push', GITHUB_REF_TYPE: 'tag', GITHUB_REF: `refs/tags/v${version}` };
  await publish({ env, fetcher: async () => ({ status: 200 }) });
  await assert.rejects(publish({ env, fetcher: async () => ({ status: 404 }) }), /Maven Central secrets are not set/);
});

test('Given a manual start or wrong version tag, when the publisher runs, then it rejects before any network operation', async () => {
  const fetcher = async () => { throw new Error('unexpected network operation'); };
  await assert.rejects(publish({ env: { GITHUB_EVENT_NAME: 'workflow_dispatch' }, fetcher }), /requires a push of a v\* tag/);
  await assert.rejects(publish({ env: {
    GITHUB_EVENT_NAME: 'push', GITHUB_REF_TYPE: 'tag', GITHUB_REF: 'refs/tags/v999.0.0',
  }, fetcher }), /Tag, POM and Cargo versions must agree/);
});
