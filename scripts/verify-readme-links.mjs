import { readFileSync, readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const args = process.argv.slice(2);
const dirIdx = args.indexOf('--dir');
const tagIdx = args.indexOf('--tag');

const readme = readFileSync('README.md', 'utf8');

// 1. Fail on any hardcoded versioned download link
const versionedMatches = [...readme.matchAll(/releases\/download\/v\d+[^\s)"']*/g)].map(
  (m) => m[0],
);
if (versionedMatches.length > 0) {
  console.error('ERROR: Found versioned release download links in README.md:');
  for (const m of versionedMatches) console.error(`  - ${m}`);
  process.exit(1);
}

// 2. Extract all /releases/latest/download/<name> asset names
const latestMatches = [
  ...readme.matchAll(/\/releases\/latest\/download\/([A-Za-z0-9._-]+)/g),
].map((m) => m[1]);
const requiredAssets = [...new Set(latestMatches)];

if (requiredAssets.length === 0) {
  console.error('ERROR: No /releases/latest/download/<name> links found in README.md.');
  process.exit(1);
}

let availableAssets = [];
if (dirIdx !== -1 && args[dirIdx + 1]) {
  availableAssets = readdirSync(args[dirIdx + 1]);
} else if (tagIdx !== -1 && args[tagIdx + 1]) {
  const tag = args[tagIdx + 1];
  const out = execFileSync('gh', ['release', 'view', tag, '--json', 'assets'], {
    encoding: 'utf8',
  });
  const parsed = JSON.parse(out);
  availableAssets = (parsed.assets || []).map((a) => a.name);
} else {
  console.error('Usage: node scripts/verify-readme-links.mjs --dir <path> | --tag <tag>');
  process.exit(1);
}

const missing = requiredAssets.filter((name) => !availableAssets.includes(name));
if (missing.length > 0) {
  console.error('ERROR: Missing release assets referenced in README.md:');
  for (const name of missing) console.error(`  - ${name}`);
  process.exit(1);
}

console.log(`OK: All ${requiredAssets.length} README download links verified.`);
