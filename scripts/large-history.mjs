import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdir } from 'node:fs/promises'

export async function createLargeHistory(root, env) {
  await mkdir(root)
  const git = (args, input) =>
    execFileSync('git', args, {
      input,
      env,
      cwd: root,
      windowsHide: true,
      encoding: 'utf8',
      maxBuffer: 2 * 1024 * 1024
    }).trim()
  git(['init', '--quiet', '--template=', '-b', 'main'])
  const commits = 25_210
  const records = []
  for (let i = 1; i <= commits; i++) {
    // Two siblings and a merge every 25 commits. Long subjects split the initial 200-row page.
    const pos = i % 25
    const branch = pos === 4 ? 'topic' : 'main'
    const subject = 'station ' + i + ' ' + (i > commits - 100 ? 'x'.repeat(6100) : 'review')
    records.push(`commit refs/heads/${branch}\nmark :${i}\n`)
    records.push(`committer Synthetic <fixture@example.invalid> ${1_700_000_000 + i} +0000\n`)
    records.push(`data ${Buffer.byteLength(subject)}\n${subject}\n`)
    if (i > 1) records.push(`from :${pos === 5 ? i - 2 : i - 1}\n`)
    if (pos === 6) records.push(`merge :${i - 2}\n`)
    if (i === 1) records.push('M 100644 inline sample.txt\ndata 5\ntest\n\n')
    records.push('\n')
  }
  git(['fast-import', '--quiet', '--date-format=raw'], records.join('') + 'done\n')
  const ids = git(['log', '--all', '--date-order', '--format=%H']).split('\n')
  assert.equal(ids.length, commits)
  return ids.map((id) => id.slice(0, 12))
}
