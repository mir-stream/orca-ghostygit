import assert from 'node:assert/strict'
import { test } from 'node:test'
import { snapshot } from './github.mjs'

test('GitHub replies stay bound to the chosen repository and object and expose only display fields', () => {
  const target = { repository: 'sample/atlas', oid: 'a'.repeat(40) }
  const response = {
    data: {
      viewer: { login: 'sample', ignored: 'hidden' },
      repository: {
        nameWithOwner: 'Sample/atlas',
        object: {
          oid: target.oid,
          statusCheckRollup: { state: 'PENDING' },
          associatedPullRequests: {
            pageInfo: { hasNextPage: false },
            nodes: [
              {
                repository: { nameWithOwner: 'upstream/atlas' },
                number: 7,
                state: 'OPEN',
                isDraft: true,
                title: 'Ferry\u202eroutes',
                url: 'https://untrusted.invalid'
              }
            ]
          }
        }
      }
    }
  }
  assert.deepEqual(snapshot(response, target), {
    state: 'ready',
    login: 'sample',
    checks: 'PENDING',
    more: false,
    pulls: [{ repository: 'upstream/atlas', number: 7, state: 'DRAFT', title: 'Ferry routes' }]
  })
  assert.deepEqual(snapshot(response, { ...target, repository: 'other/atlas' }), {
    state: 'unavailable'
  })
  assert.deepEqual(snapshot(response, { ...target, oid: 'b'.repeat(40) }), { state: 'unavailable' })
  response.data.repository.object.associatedPullRequests.nodes[0].repository.nameWithOwner =
    'x/../y'
  assert.deepEqual(snapshot(response, target), { state: 'unavailable' })
})
