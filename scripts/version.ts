/**
 * Sets the app version everywhere it lives (package.json, tauri.conf.json,
 * Cargo.toml) so a release is one command:  bun run version 0.2.0
 * The updater compares this version with the one in the release feed.
 */
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error("usage: bun run version <semver>   e.g. bun run version 0.2.0");
  process.exit(1);
}

const json = (path: string, edit: (o: Record<string, unknown>) => void) => {
  const o = JSON.parse(readFileSync(path, "utf8"));
  edit(o);
  writeFileSync(path, JSON.stringify(o, null, 2) + "\n");
};

json("package.json", (o) => (o.version = version));
json("src-tauri/tauri.conf.json", (o) => (o.version = version));

const cargo = readFileSync("src-tauri/Cargo.toml", "utf8");
// Only the [package] version (the first `version =` line).
writeFileSync("src-tauri/Cargo.toml", cargo.replace(/^version = ".*"$/m, `version = "${version}"`));

console.log(`Version set to ${version}. Next: commit, then  git tag v${version} && git push --follow-tags`);
