import * as React from 'react'
import { SeasonalSnowMode } from '../../lib/app-state'

interface ISeasonalSnowProps {
  readonly mode: SeasonalSnowMode
}

interface ISnowflake {
  x: number
  y: number
  radius: number
  speedY: number
  driftAmp: number
  driftFreq: number
  phase: number
  opacity: number
  layer: 0 | 1 | 2
}

/**
 * Returns whether seasonal snow should be displayed for the given mode and date.
 * In `auto` mode, snow is active during winter months (December, January, February).
 */
export function isSeasonalSnowActive(
  mode: SeasonalSnowMode,
  now: Date = new Date()
): boolean {
  if (mode === 'off') {
    return false
  }
  if (mode === 'on') {
    return true
  }
  const month = now.getMonth()
  return month === 11 || month === 0 || month === 1
}

function randomUnit(): number {
  const buf = new Uint32Array(1)
  window.crypto.getRandomValues(buf)
  return buf[0] / 0x100000000
}

function createSnowflake(
  width: number,
  height: number,
  spawnAtTop: boolean
): ISnowflake {
  const roll = randomUnit()
  const layer: 0 | 1 | 2 = roll < 0.48 ? 0 : roll < 0.85 ? 1 : 2

  const radius =
    layer === 0
      ? 0.7 + randomUnit() * 0.5
      : layer === 1
        ? 1.2 + randomUnit() * 0.7
        : 1.9 + randomUnit() * 0.8

  const speedY =
    layer === 0
      ? 14 + randomUnit() * 10
      : layer === 1
        ? 24 + randomUnit() * 14
        : 36 + randomUnit() * 18

  const opacity =
    layer === 0
      ? 0.25 + randomUnit() * 0.2
      : layer === 1
        ? 0.4 + randomUnit() * 0.25
        : 0.55 + randomUnit() * 0.25

  return {
    x: randomUnit() * width,
    y: spawnAtTop ? -radius * 2 - randomUnit() * 20 : randomUnit() * height,
    radius,
    speedY,
    driftAmp: 8 + randomUnit() * 16,
    driftFreq: 0.35 + randomUnit() * 0.65,
    phase: randomUnit() * Math.PI * 2,
    opacity,
    layer,
  }
}

function getTargetFlakeCount(width: number, height: number): number {
  return Math.min(72, Math.max(24, Math.round((width * height) / 24000)))
}

/**
 * Lightweight, theme-aware seasonal snowfall overlay rendered on a
 * non-interactive fixed canvas.
 */
export const SeasonalSnow: React.FC<ISeasonalSnowProps> = ({ mode }) => {
  const canvasRef = React.useRef<HTMLCanvasElement | null>(null)
  const [prefersReducedMotion, setPrefersReducedMotion] = React.useState(
    () =>
      typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches
  )

  React.useEffect(() => {
    if (
      typeof window === 'undefined' ||
      typeof window.matchMedia !== 'function'
    ) {
      return
    }
    const media = window.matchMedia('(prefers-reduced-motion: reduce)')
    const onChange = () => setPrefersReducedMotion(media.matches)
    onChange()
    media.addEventListener('change', onChange)
    return () => media.removeEventListener('change', onChange)
  }, [])

  const active = isSeasonalSnowActive(mode) && !prefersReducedMotion

  React.useEffect(() => {
    if (!active) {
      return
    }

    const canvas = canvasRef.current
    if (!canvas) {
      return
    }

    const ctx = canvas.getContext('2d')
    if (!ctx) {
      return
    }

    let width = window.innerWidth
    let height = window.innerHeight
    let dpr = Math.min(window.devicePixelRatio || 1, 2)
    let isDarkTheme = document.body.classList.contains('theme-dark')
    let flakes: ISnowflake[] = []
    let animationFrameId: number | null = null
    let lastTimestamp = 0
    let elapsed = 0

    const syncCanvasSize = () => {
      width = window.innerWidth
      height = window.innerHeight
      dpr = Math.min(window.devicePixelRatio || 1, 2)
      canvas.width = Math.max(1, Math.floor(width * dpr))
      canvas.height = Math.max(1, Math.floor(height * dpr))
      canvas.style.width = `${width}px`
      canvas.style.height = `${height}px`
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0)

      const targetCount = getTargetFlakeCount(width, height)
      if (flakes.length === 0) {
        flakes = Array.from({ length: targetCount }, () =>
          createSnowflake(width, height, false)
        )
      } else if (flakes.length < targetCount) {
        while (flakes.length < targetCount) {
          flakes.push(createSnowflake(width, height, false))
        }
      } else if (flakes.length > targetCount) {
        flakes.length = targetCount
      }
    }

    const themeObserver = new MutationObserver(() => {
      isDarkTheme = document.body.classList.contains('theme-dark')
    })
    themeObserver.observe(document.body, {
      attributes: true,
      attributeFilter: ['class'],
    })

    const renderFrame = (timestamp: number) => {
      if (document.hidden) {
        animationFrameId = null
        return
      }

      if (lastTimestamp === 0) {
        lastTimestamp = timestamp
      }
      const dt = Math.min((timestamp - lastTimestamp) / 1000, 0.05)
      lastTimestamp = timestamp
      elapsed += dt

      ctx.clearRect(0, 0, width, height)

      for (let i = 0; i < flakes.length; i++) {
        const flake = flakes[i]
        flake.y += flake.speedY * dt
        const swayX =
          Math.sin(elapsed * flake.driftFreq + flake.phase) * flake.driftAmp

        const drawX = flake.x + swayX
        const drawY = flake.y

        if (drawY - flake.radius * 2 > height) {
          flakes[i] = createSnowflake(width, height, true)
          continue
        }

        if (isDarkTheme) {
          if (flake.layer === 2) {
            ctx.beginPath()
            ctx.arc(drawX, drawY, flake.radius * 1.5, 0, Math.PI * 2)
            ctx.fillStyle = `rgba(200, 226, 255, ${flake.opacity * 0.22})`
            ctx.fill()
          }
          ctx.beginPath()
          ctx.arc(drawX, drawY, flake.radius, 0, Math.PI * 2)
          ctx.fillStyle = `rgba(238, 246, 255, ${flake.opacity})`
          ctx.fill()
        } else {
          const lightAlpha = Math.min(0.65, flake.opacity * 0.8)
          if (flake.layer === 2) {
            ctx.beginPath()
            ctx.arc(drawX, drawY, flake.radius * 1.5, 0, Math.PI * 2)
            ctx.fillStyle = `rgba(145, 182, 224, ${lightAlpha * 0.25})`
            ctx.fill()
          }
          ctx.beginPath()
          ctx.arc(drawX, drawY, flake.radius, 0, Math.PI * 2)
          ctx.fillStyle = `rgba(122, 162, 212, ${lightAlpha})`
          ctx.fill()
        }
      }

      animationFrameId = window.requestAnimationFrame(renderFrame)
    }

    const startAnimation = () => {
      if (animationFrameId === null && !document.hidden) {
        lastTimestamp = 0
        animationFrameId = window.requestAnimationFrame(renderFrame)
      }
    }

    const onVisibilityChange = () => {
      if (document.hidden) {
        if (animationFrameId !== null) {
          window.cancelAnimationFrame(animationFrameId)
          animationFrameId = null
        }
      } else {
        startAnimation()
      }
    }

    syncCanvasSize()
    window.addEventListener('resize', syncCanvasSize)
    document.addEventListener('visibilitychange', onVisibilityChange)
    startAnimation()

    return () => {
      if (animationFrameId !== null) {
        window.cancelAnimationFrame(animationFrameId)
      }
      window.removeEventListener('resize', syncCanvasSize)
      document.removeEventListener('visibilitychange', onVisibilityChange)
      themeObserver.disconnect()
    }
  }, [active])

  if (!active) {
    return null
  }

  return (
    <canvas
      ref={canvasRef}
      style={{
        position: 'fixed',
        top: 0,
        left: 0,
        right: 0,
        bottom: 0,
        pointerEvents: 'none',
        zIndex: 9999,
      }}
    />
  )
}
