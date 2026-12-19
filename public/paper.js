// The print and folded surface are made locally. Nothing from the class is
// captured as a screenshot, sent to another service, or saved as an image.
const reduced = matchMedia("(prefers-reduced-motion: reduce)")
const W = 212, H = 152, SIZE = 300
const quality = Math.min(window.devicePixelRatio || 1, 2)
const clamp = (x, min, max) => Math.max(min, Math.min(max, x))
const colors = { event: "Kegiatan", comment: "Komentar", feedback: "Komentar pribadi",
  note: "Catatan", task: "Tugas", material: "Materi", post: "Pengumuman" }

function printSheet(source, deleting) {
  const sheet = document.createElement("canvas")
  sheet.width = W * 2
  sheet.height = H * 2
  const ctx = sheet.getContext("2d")
  ctx.scale(2, 2)
  const text = selector => source.querySelector(selector)?.textContent.trim()
  const heading = deleting ? colors[source.dataset.paper.split("-")[0]] :
    text(".sheet-heading strong") || text(".agenda-meta") || "Agenda"
  const name = deleting ? "" : text(".sheet-title>span,.agenda-title") || ""
  const stamp = deleting ? "" : text(".sheet-time>span") || ""
  const ink = source.closest(".dark") && !deleting
  const paper = ink ? "#344966" : "#f8faff"
  ctx.beginPath()
  ctx.roundRect(0, 0, W, H, 11)
  ctx.clip()
  ctx.fillStyle = paper
  ctx.fillRect(0, 0, W, H)
  ctx.fillStyle = ink ? "#aac8ee" : "#8eb4e3"
  ctx.fillRect(0, H - 10, W, 10)
  ctx.fillStyle = ink ? "#f0f6ff" : "#223859"
  function line(s, maxWidth, y) {
    let out = s
    while (out && ctx.measureText(out + "…").width > maxWidth) out = out.slice(0, -1)
    ctx.fillText(out === s ? s : out + "…", 17, y)
    return s.slice(out.length)
  }
  ctx.font = '700 18px "DM Sans", sans-serif'
  line(heading || "Agenda", W - 34, 32)
  ctx.fillStyle = ink ? "#bdcef0" : "#597aa8"
  ctx.fillRect(17, 45, W - 34, 1)
  if (deleting) {
    ctx.fillStyle = "#c9d8ed"
    for (let i = 0; i < 5; i++) ctx.fillRect(17, 61 + i * 14, [148, 170, 93, 156, 75][i], 5)
  } else {
    ctx.fillStyle = ink ? "#ebf2ff" : "#304660"
    ctx.font = "500 15px Roboto, sans-serif"
    line(line(name, W - 34, 70), W - 34, 90)
    ctx.fillStyle = ink ? "#b7d3ff" : "#4a74ac"
    ctx.font = '600 13px "DM Sans", sans-serif'
    line([text(".sheet-heading small"), stamp].filter(Boolean).join("   ·   "), W - 34, 123)
  }
  for (let i = 0; i < 1900; i++) {
    ctx.fillStyle = i % 2 ? "#34547713" : "#ffffff65"
    ctx.fillRect(Math.random() * W, Math.random() * H, .65, .65)
  }
  return sheet
}

// Two textured triangles per cell. Depth is projected into the page and
// the face normal determines how much light each fold catches.
function surface(ctx, sheet, amount) {
  ctx.clearRect(-SIZE / 2, -SIZE / 2, SIZE, SIZE)
  if (amount <= .01) {
    ctx.drawImage(sheet, -W / 2, -H / 2, W, H)
    return
  }
  const cols = 12, rows = 9, dx = W / cols, dy = H / rows
  const points = []
  const faces = []
  for (let row = 0; row <= rows; row++) {
    for (let col = 0; col <= cols; col++) {
      const u = col * dx, v = row * dy
      const x = u / W * 2 - 1, y = v / H * 2 - 1
      const r = Math.hypot(x, y)
      const fold = Math.sin(13 * x + 6 * y) + Math.cos(11 * y - x * 4) + .65 * Math.sin(18 * r)
      const z = amount * (13 * fold + 24 * (1 - r * r))
      const scale = (1 - amount * (.34 + .27 * r)) * 420 / (420 - z)
      points.push({
        x: W / 2 * x * scale + amount * (8 * Math.sin(8 * y + 3 * x) + 2 * fold),
        y: H / 2 * y * scale + amount * (8 * Math.cos(9 * x - 4 * y) - 3 * fold),
        z, u, v,
      })
      if (!row || !col) continue
      const k = points.length - 1
      const a = points[k - cols - 2], b = points[k - cols - 1], c = points[k - 1], d = points[k]
      faces.push([a, b, c], [d, c, b])
    }
  }
  faces.sort(([a,b,c], [p,q,r]) => a.z + b.z + c.z - p.z - q.z - r.z)
  for (const [a, b, c] of faces) {
    const ux = (b.x - a.x) / (b.u - a.u), uy = (b.y - a.y) / (b.u - a.u)
    const vx = (c.x - a.x) / (c.v - a.v), vy = (c.y - a.y) / (c.v - a.v)
    const uz = (b.z - a.z) / (b.u - a.u), vz = (c.z - a.z) / (c.v - a.v)
    const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx
    const light = (-.44 * nx - .46 * ny + .78 * nz) / (Math.hypot(nx, ny, nz) || 1)
    const x = (a.x + b.x + c.x) / 3, y = (a.y + b.y + c.y) / 3
    ctx.save()
    ctx.beginPath()
    for (const pt of [a,b,c]) ctx.lineTo(x + (pt.x - x) * 1.085, y + (pt.y - y) * 1.085)
    ctx.closePath()
    ctx.clip()
    if (nz > 0) {
      ctx.save()
      ctx.transform(ux, uy, vx, vy, a.x, a.y)
      ctx.drawImage(sheet, -a.u, -a.v, W, H)
      ctx.restore()
    } else {
      ctx.fillStyle = "#edf2fa"
      ctx.fill()
    }
    ctx.fillStyle = light < .78 ? "#192e50" : "#ffffff"
    ctx.globalAlpha = clamp(Math.abs(light - .78) * amount * .76, 0, .58)
    ctx.fill()
    ctx.restore()
  }
}

export function point(element) {
  const r = element.getBoundingClientRect()
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 }
}

export function paper(source, position, deleting = false) {
  const flat = reduced.matches
  if (flat && deleting) return
  const sheet = printSheet(source, deleting)
  const canvas = document.createElement("canvas")
  canvas.className = "paper-effect"
  canvas.dataset.effect = deleting ? "delete" : "drag"
  canvas.setAttribute("aria-hidden", "true")
  canvas.width = canvas.height = SIZE * quality
  const ctx = canvas.getContext("2d")
  ctx.scale(quality, quality)
  ctx.translate(SIZE / 2, SIZE / 2)
  document.body.append(canvas)
  if (canvas.showPopover) {
    canvas.popover = "manual"
    canvas.showPopover()
  }
  let frame, amount = 0
  function move({ x, y }, tilt = 0, scale = 1) {
    position = { x, y }
    canvas.style.transform = "translate3d(" + (x - SIZE / 2) + "px," + (y - SIZE / 2) +
      "px,0) rotate(" + tilt + "deg) scale(" + scale + ")"
  }
  function run(duration, draw, done) {
    cancelAnimationFrame(frame)
    const start = performance.now()
    const step = now => {
      const t = reduced.matches ? 1 : clamp((now - start) / duration, 0, 1)
      draw(t)
      if (t < 1 && canvas.isConnected) frame = requestAnimationFrame(step)
      else done?.()
    }
    step(start)
  }
  move(position)
  if (deleting) {
    const { x, y } = position
    run(660, t => {
      amount = Math.sin(Math.min(1, t * 1.45) * Math.PI / 2)
      surface(ctx, sheet, amount)
      move({ x:x + t * 40, y:y + 78 * t * t - Math.sin(t * Math.PI) * 36 },
        -14 * t + t * t * 76, 1 - t ** 4)
      canvas.style.opacity = String(clamp((1 - t) * 4, 0, 1))
    }, () => canvas.remove())
    return
  }
  if (flat) surface(ctx, sheet, 0)
  else run(510, t => {
    amount = .62 * (1 - (1 - t) ** 3)
    surface(ctx, sheet, amount)
  })
  return {
    move,
    release(target) {
      const { x, y } = position
      const peak = amount
      run(320, t => {
        const rest = (1 - t) ** 3
        surface(ctx, sheet, peak * rest)
        move({x:target.x + (x - target.x) * rest, y:target.y + (y - target.y) * rest}, 0, 1 - .4 * t * t)
        canvas.style.opacity = String(Math.min(1, (1 - t) * 2.5))
      }, () => canvas.remove())
    },
  }
}

document.addEventListener("sea-paper-delete", e => {
  if (reduced.matches) return
  const source = e.target
  const anchor = source.closest("sea-agenda") || source
  const pos = point(anchor)
  if (!anchor.getClientRects().length) return
  pos.x = clamp(pos.x, 108, innerWidth - 108)
  pos.y = clamp(pos.y, 100, innerHeight - 100)
  paper(source, pos, true)
}, true)
