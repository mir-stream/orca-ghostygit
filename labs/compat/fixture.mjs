import { execFileSync } from 'node:child_process'
import { mkdir } from 'node:fs/promises'

function history() {
  const data = (value) => `data ${Buffer.byteLength(value)}\n${value}\n`
  const records = []
  for (let i = 1; i <= 205; i++) {
    // Commits 4 and 5 fork from 3. Their merge lands on the final row of page one.
    const branch = i === 4 ? 'topic' : 'main'
    records.push(`commit refs/heads/${branch}\nmark :${i}\n`)
    records.push(`committer Example <author@example.invalid> ${1_700_000_000 + i} +0000\n`)
    records.push(data(`변경 ${i}`))
    if (i > 1) {
      records.push(`from :${i === 5 ? 3 : i - 1}\n`)
    }
    if (i === 6) {
      records.push('merge :4\n')
    }
    records.push('M 100644 inline 문서/파일.txt\n', data(`내용 ${i}\n`))
    if (i >= 204) {
      const context = ('x'.repeat(699) + '\n').repeat(1024)
      records.push('M 100644 inline context.txt\n', data(`${context}end ${i}\n`))
      if (i === 204) {
        records.push('M 100644 inline draft.txt\n', data('unchanged\n'))
      } else {
        records.push('R draft.txt final.txt\n')
      }
    }
    records.push('\n')
  }
  return records.join('') + 'done\n'
}

export async function createHistory(fixture, env) {
  const git = (args, input) =>
    execFileSync('git', args, { cwd: fixture, input, env, windowsHide: true })
  await mkdir(fixture)
  git(['init', '--quiet', '--template=', '.'])
  git(['symbolic-ref', 'HEAD', 'refs/heads/main'])
  git(['fast-import', '--quiet', '--date-format=raw'], history())
}
