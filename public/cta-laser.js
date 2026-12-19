import { VERTEX, FRAGMENT, link, locate, buildTints, impactAt, INTRO_END } from "./vendor/react-bits/laser-flow.js"

// A single transparent WebGL layer behind the classroom call to action.
// The link and all of the type remain in the normal document.
export function mount(host) {
  const canvas = host.querySelector("canvas")
  const stage = host.closest(".laser-stage")
  const card = stage.querySelector(".cta")
  const gl = canvas?.getContext("webgl2", {
    alpha:true, premultipliedAlpha:true, antialias:false, depth:false, stencil:false,
    powerPreference:"low-power",
  })
  if (!gl) return
  const parallel = gl.getExtension("KHR_parallel_shader_compile")
  const program = link(gl, VERTEX, FRAGMENT)
  if (!program) return
  const vertices = gl.createBuffer()
  const controller = new AbortController()
  const { signal } = controller
  const pointer = { x:0, y:0, active:false }
  let x = 0, y = 0, strength = 0
  let visible = false, paused = false, dirty = true
  let raf = 0, last = 0, time = 0, intro = 0, uniforms
  let width, height, scale, surface, spread, beamX

  function prepare() {
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return false
    gl.useProgram(program)
    gl.bindBuffer(gl.ARRAY_BUFFER, vertices)
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 3,-1, -1,3]), gl.STATIC_DRAW)
    const position = gl.getAttribLocation(program, "aPosition")
    gl.enableVertexAttribArray(position)
    gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0)
    uniforms = locate(gl, program, [
      "uResolution","uDpr","uScale","uTime","uBeamX","uSurface","uRadius","uIntro","uPour","uRun",
      "uLens","uAtmosphere","uAmount","uShape","uExtra","uTheme","uTint",
    ])
    return true
  }

  // Read geometry only when the panel or the theme changes, not on each frame.
  function layout() {
    const box = host.getBoundingClientRect()
    const rect = card.getBoundingClientRect()
    width = Math.max(1, box.width)
    height = Math.max(1, box.height)
    const ratio = Math.min(devicePixelRatio || 1, 1.6, 1440 / width, Math.sqrt(900000 / (width * height)))
    canvas.width = Math.round(width * ratio)
    canvas.height = Math.round(height * ratio)
    const left = rect.left - box.left, right = rect.right - box.left
    surface = { left, right, top:rect.top - box.top }
    // A taller waterfall should lengthen the beam without widening the glow.
    scale = Math.max(.4, Math.min(width / 610, rect.height / 308, 1.45))
    const style = getComputedStyle(host)
    beamX = left + rect.width * parseFloat(style.getPropertyValue("--beam-x")) / 100
    spread = Math.min(3, Math.max(1.2, rect.width / (388 * scale)))
    const dark = style.colorScheme === "dark"
    const rgb = style.getPropertyValue("--laser-rgb").trim() || "34 100 232"
    const tints = buildTints(rgb.split(/\s+/).map(value => Number(value) / 255))
    const u = uniforms
    gl.viewport(0, 0, canvas.width, canvas.height)
    gl.uniform2f(u.uResolution, width, height)
    gl.uniform1f(u.uDpr, canvas.width / width)
    gl.uniform1f(u.uScale, scale)
    gl.uniform1f(u.uBeamX, beamX)
    gl.uniform4f(u.uSurface, left, surface.top, right, rect.bottom - box.top)
    gl.uniform1f(u.uRadius, parseFloat(getComputedStyle(card).borderTopLeftRadius))
    gl.uniform4f(u.uAmount, dark ? 1.02 : 1.34, dark ? .24 : .28, 1.25, 1.35)
    gl.uniform4f(u.uShape, 1.15, 1.3, spread, .63)
    gl.uniform4f(u.uExtra, 1.2, 0, 56.27, 21.09)
    gl.uniform1f(u.uTheme, dark ? 0 : 1)
    gl.uniform3fv(u.uTint, tints)
    dirty = false
  }

  function frame(now) {
    raf = 0
    if (!visible || document.hidden || signal.aborted || gl.isContextLost()) return
    if (!uniforms) {
      if (parallel && !gl.getProgramParameter(program, parallel.COMPLETION_STATUS_KHR)) return wake()
      if (!prepare()) return dispose()
    }
    if (!paused && last && now - last < 1000 / 46) return wake()
    const dt = last ? Math.min(.1, (now - last) / 1000) : 1 / 60
    last = now
    if (dirty) layout()
    if (!paused) {
      time += 1.18 * dt
      intro = Math.min(INTRO_END, intro + dt)
      const follow = 1 - Math.exp(-dt * 9)
      x += (pointer.x - x) * follow
      y += (pointer.y - y) * follow
      strength += (Number(pointer.active) - strength) * (1 - Math.exp(-dt * 3.2))
    } else if (intro < .8) intro = INTRO_END
    const p = impactAt(surface, height, beamX, scale, spread, intro)
    const u = uniforms
    gl.uniform1f(u.uTime, time)
    gl.uniform3f(u.uIntro, p.front, p.bloom, p.flash)
    gl.uniform4f(u.uPour, p.frontL, p.frontR, p.fillL, p.fillR)
    gl.uniform2f(u.uRun, p.runFront, p.beadStrength)
    gl.uniform1f(u.uAtmosphere, p.atmosphere)
    gl.uniform4f(u.uLens, x, y, 95 * scale, strength)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    if (!host.hasAttribute("data-rendered")) host.setAttribute("data-rendered", "")
    if (!paused) wake()
  }

  function wake() {
    if (!raf && visible && !document.hidden && !signal.aborted) raf = requestAnimationFrame(frame)
  }
  function refresh() {
    dirty = true
    paused = stage.classList.contains("paused")
    last = 0
    wake()
  }
  function stop() {
    visible = false
    cancelAnimationFrame(raf)
    raf = last = 0
    pointer.active = false
  }
  const resize = new ResizeObserver(refresh)
  resize.observe(host)
  resize.observe(card)
  const changes = new MutationObserver(refresh)
  const options = { attributes:true, attributeFilter:["class"] }
  changes.observe(host.closest(".public"), options)
  changes.observe(stage, options)
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", refresh, { signal })
  document.addEventListener("visibilitychange", refresh, { signal })
  stage.addEventListener("pointermove", event => {
    if (!visible || paused || event.pointerType === "touch") return
    const rect = host.getBoundingClientRect()
    pointer.x = event.clientX - rect.left
    pointer.y = event.clientY - rect.top
    if (!pointer.active) { x = pointer.x; y = pointer.y }
    pointer.active = true
  }, { signal, passive:true })
  stage.addEventListener("pointerleave", () => { pointer.active = false }, { signal })
  canvas.addEventListener("webglcontextlost", dispose, { signal })

  function dispose() {
    if (signal.aborted) return
    stop()
    controller.abort()
    resize.disconnect()
    changes.disconnect()
    host.removeAttribute("data-rendered")
    if (!gl.isContextLost()) {
      gl.deleteBuffer(vertices)
      gl.deleteProgram(program)
    }
  }
  return { start() { visible = true; refresh() }, stop, dispose }
}
