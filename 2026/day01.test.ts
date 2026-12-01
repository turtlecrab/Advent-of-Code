import { getSortedIds } from './day01'

const testInput = `57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76`

describe('Day01', () => {
  it('works for test input', () => {
    const mostCommon = getSortedIds(testInput.split('\n')).slice(0, 3)

    expect(mostCommon.includes(76)).toBeTruthy()
    expect(mostCommon.includes(57)).toBeTruthy()
    expect(mostCommon.includes(43)).toBeTruthy()
  })
})
