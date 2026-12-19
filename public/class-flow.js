// Animated classroom illustration. The papers, labels and controls are HTML.
// Only the light emitted by the scanner is drawn on this transparent canvas.
const clamp = x => Math.max(0, Math.min(1, x))
const smooth = x => x * x * (3 - 2 * x)
const random = Math.random
const particles = count => Array.from({ length:count }, () => ({
  start:random(), drift:random() * 6.28, speed:.36 + random() * .52,
  offset:(random() + random() + random() - 1.5) * 1.9,
  size:.55 + random() ** 3 * 1.36, glint:random() < .017,
}))

function lightField(canvas) {
  const ctx = canvas.getContext("2d")
  if (!ctx) return { resize() {}, draw() {} }
  const dust = particles(1160)
  const jets = Array.from({ length:4 }, () => particles(610))
  let width, height, axis, top, pageHeight, reach, unit, centers, palette, dark

  function resize(page, rows) {
    const rect = canvas.getBoundingClientRect()
    const ratio = Math.min(devicePixelRatio || 1, 2)
    width = rect.width
    height = rect.height
    canvas.width = Math.round(width * ratio)
    canvas.height = Math.round(height * ratio)
    ctx.scale(ratio, ratio)
    dark = getComputedStyle(canvas).colorScheme === "dark"
    palette = dark
      ? ["#b985ff", "#64afff", "#be89ff", "#ffb365", "#45e5bf", "#f3e0ff"]
      : ["#8e45ff", "#206cff", "#8741f1", "#e97a22", "#09aa89", "#853dff"]
    axis = width / 2
    pageHeight = page.offsetHeight
    top = (height - pageHeight) / 2
    unit = pageHeight / 312
    reach = rows[0].getBoundingClientRect().left - rect.left - axis
    centers = rows.map(row => {
      const r = row.getBoundingClientRect()
      return r.top - rect.top + r.height / 2
    })
  }

  function fleck(p, x, y, color, intensity) {
    ctx.fillStyle = color
    ctx.globalAlpha = clamp(intensity)
    const size = p.size * (.42 + unit * .58)
    ctx.fillRect(x, y, size, size)
    if (p.glint) {
      ctx.globalAlpha *= .55
      ctx.fillRect(x - 2*size, y, size*5, .7)
      ctx.fillRect(x, y - 2*size, .7, size*5)
    }
  }

  function draw(time) {
    ctx.clearRect(0, 0, width, height)
    ctx.globalCompositeOperation = dark ? "lighter" : "source-over"
    const middle = height / 2
    // Each jet converges on a measured row center, even as the panel scales.
    for (const [index, jet] of jets.entries()) {
      const phase = 1.9 * time + index * 1.7
      const source = middle + ((index - 1.5) * 21 + Math.sin(phase) * 9) * unit
      const length = Math.min(jet.length, Math.round(92 + reach * 2.04))
      for (let i = 0; i < length; i++) {
        const p = jet[i]
        const t = (p.start + time * p.speed) % 1
        const converge = smooth(t)
        const wave = Math.sin(6.3*t - phase) * (1-t) + Math.sin(10*t + phase) * .4
        const bend = wave * Math.sin(Math.PI*t) * Math.min(24, reach * .16)
        const spread = (1 - t) ** 1.75 * 40 + 1.6 + Math.sin(Math.PI*t) * 7
        const x = axis + t * reach
        const y = source + (centers[index] - source) * converge +
          (bend + spread * p.offset + Math.sin(p.drift + time * 4) * (1-t) * 6) * unit
        const color = t < .16 + p.size * .11 ? palette[0] : palette[index + 1]
        const light = .63 + Math.sin(p.drift + time * 4) * .26
        fleck(p, x, y, color, light * (.54 + t * .52))
      }
    }

    // Dust on both sides of the scan line, plus a few short lens streaks.
    for (let i = 0; i < dust.length * Math.min(1, unit); i++) {
      const p = dust[i]
      const t = (p.start + time * p.speed * .12) % 1
      const x = axis + (p.offset * 9 - 6 + Math.sin(time * 2 + p.drift) * 7) * unit
      const y = top + t * pageHeight
      const light = (.64 + .36 * Math.sin(p.drift + time * 5)) * clamp(32 * t * (1-t))
      fleck(p, x, y, i % 4 ? palette[0] : palette[5], light)
    }
    for (let i = 0; i < 8; i++) {
      const y = top + ((i * .382 + time * .062) % 1) * pageHeight
      const length = (64 + 52 * Math.cos(i * 1.3 + time)) * unit
      const flare = ctx.createLinearGradient(axis-length, y, axis+length, y)
      flare.addColorStop(0, "transparent")
      flare.addColorStop(.5, palette[0])
      flare.addColorStop(1, "transparent")
      ctx.fillStyle = flare
      ctx.globalAlpha = .16 + .11 * Math.sin(i + time * 2)
      ctx.fillRect(axis-length, y, 2*length, .9)
    }
    ctx.globalAlpha = 1
  }
  return { resize, draw }
}

export function mount(host) {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)")
  const pages = [...host.querySelectorAll(".flow-paper")]
  const results = [...host.querySelectorAll(".flow-result")]
  const fields = results.map(el => [...el.querySelectorAll(".flow-field")])
  const light = lightField(host.querySelector("canvas"))
  const events = new AbortController()
  const { signal } = events
  let raf = 0, previous = 0, cycle = .02, active = -1, jump = null
  let dirty = true, pitch, visible = false, paused = false

  function updateDocument() {
    const current = Math.floor(cycle) % pages.length
    const progress = cycle % 1
    if (current !== active || dirty) {
      active = current
      host.toggleAttribute("data-moving", !reduced.matches)
      host.toggleAttribute("data-ready", true)
      results.forEach((result, i) => {
        result.hidden = i !== active
        pages[i].hidden = reduced.matches && i !== active
      })
      if (dirty) {
        const page = pages[active]
        pitch = page.offsetWidth * 1.245
        light.resize(page, fields[active])
        dirty = false
      }
    }
    pages.forEach((page, i) => {
      const offset = (i + pages.length - active) % pages.length - progress
      const angle = -1.6 * clamp(offset / 1.6) ** 2
      page.style.transform = reduced.matches ? "" :
        "translate3d(" + (-offset * pitch) + "px,0,0) rotate(" + angle + "deg)"
    })
    const panel = results[active]
    const completion = paused || reduced.matches ? 1 : clamp(progress * 2.15)
    panel.style.setProperty("--scanned", completion * 100 + "%")
    panel.toggleAttribute("data-done", completion >= 1)
    fields[active].forEach((row, i) => {
      const reveal = paused || reduced.matches ? 1 : smooth(clamp((progress - .065 * i) / .13))
      row.style.opacity = .16 + .84 * reveal
      row.style.filter = reveal === 1 ? "" : "blur(" + ((1-reveal)*3.5) + "px)"
    })
    light.draw(cycle * 4)
  }

  function tick(now) {
    raf = 0
    if (!visible || document.hidden || signal.aborted) return
    const dt = previous ? Math.min(80, now - previous) : 0
    if (previous && dt < 15 && !paused && !reduced.matches && !dirty) return wake()
    previous = now
    if (!paused && !reduced.matches) {
      if (jump) {
        jump.elapsed += dt
        const t = clamp(jump.elapsed / 610)
        cycle = jump.from + (jump.to - jump.from) * smooth(t)
        if (t === 1) jump = null
      } else cycle += dt / 4000
      wake()
    }
    updateDocument()
  }
  function wake() {
    if (!raf && visible && !document.hidden) raf = requestAnimationFrame(tick)
  }
  function refresh() {
    visible = host.hasAttribute("data-visible")
    paused = host.classList.contains("paused")
    previous = 0
    dirty = true
    wake()
  }
  function next() {
    const to = Math.floor(cycle) + 1.08
    if (paused || reduced.matches) {
      cycle = to
      jump = null
    } else jump = { from:cycle, to, elapsed:0 }
    wake()
  }
  host.querySelector(".flow-axis").addEventListener("click", next, { signal })
  reduced.addEventListener("change", () => {
    cycle = 0
    jump = null
    refresh()
  }, { signal })
  document.addEventListener("visibilitychange", refresh, { signal })
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", refresh, { signal })
  const changes = new MutationObserver(refresh)
  changes.observe(host, { attributes:true, attributeFilter:["class", "data-visible"] })
  changes.observe(host.closest(".public"), { attributes:true, attributeFilter:["class"] })
  const resize = new ResizeObserver(refresh)
  resize.observe(host)
  refresh()
  return () => {
    events.abort()
    changes.disconnect()
    resize.disconnect()
    cancelAnimationFrame(raf)
  }
}
