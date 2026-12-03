import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const bumpType = process.argv[2];
if (!['patch', 'minor', 'major'].includes(bumpType)) {
  console.error('Usage: pnpm release <patch|minor|major>');
  process.exit(1);
}

const git = (args) => execFileSync('git', args, { encoding: 'utf8' }).trim();

if (git(['status', '--porcelain']) !== '') {
  console.error('ERROR: Working tree is not clean. Commit or stash changes first.');
  process.exit(1);
}

const branch = git(['rev-parse', '--abbrev-ref', 'HEAD']);
if (branch !== 'main') {
  console.error(`ERROR: Releases must be created from 'main' (current: '${branch}').`);
  process.exit(1);
}

const pkg = JSON.parse(readFileSync('package.json', 'utf8'));
const [maj, min, pat] = pkg.version.split('.').map(Number);
const nextVersion =
  bumpType === 'major'
    ? `${maj + 1}.0.0`
    : bumpType === 'minor'
      ? `${maj}.${min + 1}.0`
      : `${maj}.${min}.${pat + 1}`;

// 1. Update package.json
pkg.version = nextVersion;
writeFileSync('package.json', JSON.stringify(pkg, null, 2) + '\n', 'utf8');

// 2. Update src-tauri/Cargo.toml
const cargoPath = 'src-tauri/Cargo.toml';
const cargo = readFileSync(cargoPath, 'utf8').replace(
  /^version = "[^"]+"/m,
  `version = "${nextVersion}"`,
);
writeFileSync(cargoPath, cargo, 'utf8');

// 3. Update src-tauri/tauri.conf.json
const tauriConfPath = 'src-tauri/tauri.conf.json';
const tauriConf = JSON.parse(readFileSync(tauriConfPath, 'utf8'));
tauriConf.version = nextVersion;
writeFileSync(tauriConfPath, JSON.stringify(tauriConf, null, 2) + '\n', 'utf8');

// 4. Update CHANGELOG.md from Conventional Commits since last tag
let lastTag = '';
try {
  lastTag = git(['describe', '--tags', '--abbrev=0']);
} catch {
  lastTag = '';
}
const range = lastTag ? `${lastTag}..HEAD` : 'HEAD';
const log = git(['log', range, '--pretty=format:%s']);
const commits = log ? log.split('\n').filter(Boolean) : ['Release ' + nextVersion];
const today = new Date().toISOString().slice(0, 10);
const section = `## [${nextVersion}] - ${today}\n\n${commits.map((c) => `- ${c}`).join('\n')}\n`;

const changelogPath = 'CHANGELOG.md';
const changelog = readFileSync(changelogPath, 'utf8');
const updatedChangelog = changelog.includes('## [Unreleased]')
  ? changelog.replace('## [Unreleased]', `## [Unreleased]\n\n${section}`)
  : `${changelog}\n${section}`;
writeFileSync(changelogPath, updatedChangelog, 'utf8');

// 5. Commit, tag, push
const tag = `v${nextVersion}`;
git(['add', 'package.json', cargoPath, tauriConfPath, changelogPath]);
git(['commit', '-m', `chore(release): ${tag}`]);
git(['tag', tag]);
git(['push', 'origin', 'main', '--tags']);

console.log(`Released ${tag}`);
