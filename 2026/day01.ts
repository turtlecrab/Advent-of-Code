import * as fs from 'fs'

const input = fs
  .readFileSync(__dirname + '/day01.input.txt', 'utf8')
  .replace(/\r/g, '')

export function getSortedIds(ids: string[]) {
  const map = new Map<number, number>()

  for (let id of ids.map(Number)) {
    if (map.has(id)) {
      map.set(id, map.get(id)! + 1)
    } else {
      map.set(id, 1)
    }
  }
  return [...map.keys()].sort((a, b) => map.get(b)! - map.get(a)!)
}

console.time('p1')
console.log(
  getSortedIds(input.split('\n'))
    .slice(0, 3)
    .reduce((a, b) => a * b),
)
console.timeEnd('p1')
console.time('p2')
console.log(
  getSortedIds(input.split('\n'))
    .slice(-3)
    .reduce((a, b) => a * b),
)
console.timeEnd('p2')
