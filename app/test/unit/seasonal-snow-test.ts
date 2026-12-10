import { isSeasonalSnowActive } from '../../src/ui/window/seasonal-snow'

describe('isSeasonalSnowActive', () => {
  it('returns true for "on" regardless of month', () => {
    expect(isSeasonalSnowActive('on', new Date(2026, 6, 15))).toBe(true)
    expect(isSeasonalSnowActive('on', new Date(2026, 11, 10))).toBe(true)
  })

  it('returns false for "off" regardless of month', () => {
    expect(isSeasonalSnowActive('off', new Date(2026, 11, 10))).toBe(false)
    expect(isSeasonalSnowActive('off', new Date(2026, 0, 5))).toBe(false)
  })

  it('returns true for "auto" during December, January, and February', () => {
    expect(isSeasonalSnowActive('auto', new Date(2026, 11, 1))).toBe(true)
    expect(isSeasonalSnowActive('auto', new Date(2026, 0, 15))).toBe(true)
    expect(isSeasonalSnowActive('auto', new Date(2026, 1, 28))).toBe(true)
  })

  it('returns false for "auto" outside winter months', () => {
    expect(isSeasonalSnowActive('auto', new Date(2026, 2, 1))).toBe(false)
    expect(isSeasonalSnowActive('auto', new Date(2026, 6, 10))).toBe(false)
    expect(isSeasonalSnowActive('auto', new Date(2026, 10, 30))).toBe(false)
  })
})
