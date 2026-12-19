// Local pointer only. The label belongs to the current Leptos layout and
// follows the signed-in person without storing or broadcasting mouse data.
const mouse = matchMedia("(any-hover: hover) and (any-pointer: fine) and (forced-colors: none)")
const reduce = matchMedia("(prefers-reduced-motion: reduce)")
const nativeTargets = [
  "input", "textarea", "select", "[contenteditable]", "iframe", "video", "audio",
  "dialog", "[popover]", ".reader", ".class-grab", ".agenda-grab", ".movable .agenda-sheet",
  ".handle", "[draggable=true]",
].join(",")

// The four corners share a moving rectangle. On entering a clickable item
// they open from the mouse tip, then fit the item's radius and follow it.
function reticle(host) {
  const frame = host.querySelector(".cursor-aim")
  const dot = host.querySelector(".cursor-dot")
  const box = { x:0, y:0, width:0, height:0, bend:0, opacity:0 }
  let item, radius, turn = 0

  function select(element) {
    let next = element?.closest("a[href],button,summary,[role=button],[role=tab],.cursor-target")
    if (next?.matches(":disabled,[aria-disabled=true]")) next = null
    if (next === item) return
    item = next
    host.toggleAttribute("data-aim", !!item)
    if (item) radius = getComputedStyle(item).borderTopLeftRadius
  }

  function draw(x, y, pressed, follow) {
    if (!item && !box.opacity) return false
    if (item && !item.isConnected) select(null)
    const rect = item?.getBoundingClientRect()
    const padding = pressed ? 2 : 5
    if (!box.opacity) {
      Object.assign(box, { x, y, width:28, height:28, bend:5 })
      turn = -32
    }
    const goal = { x, y, width:28, height:28, bend:5, opacity:0 }
    if (rect) {
      const cx = rect.left + rect.width / 2, cy = rect.top + rect.height / 2
      const nudge = v => reduce.matches ? 0 : Math.max(-2, Math.min(2, v * .032))
      const r = radius.endsWith("%") ? rect.height * parseFloat(radius) / 100 : parseFloat(radius)
      goal.x = cx + nudge(x - cx)
      goal.y = cy + nudge(y - cy)
      goal.width = rect.width + 2 * padding
      goal.height = rect.height + 2 * padding
      goal.bend = Math.min(r + padding, goal.height * .415, goal.width * .415, 28)
      goal.opacity = 1
      dot.style.transform = "translate(" + x + "px," + y + "px) scale(" + (pressed ? .7 : 1) + ")"
    }
    let moving = false
    for (const key in goal) {
      const delta = (box[key] - goal[key]) * follow
      const changing = Math.abs(delta) > (key === "opacity" ? .01 : .15)
      box[key] = goal[key] + (changing ? delta : 0)
      moving ||= changing
    }
    turn *= follow
    const arm = Math.min(box.width * .42, box.height * .42, Math.max(box.bend + 4, 12))
    frame.style.setProperty("--arm", arm + "px")
    frame.style.setProperty("--bend", box.bend + "px")
    frame.style.width = box.width + "px"
    frame.style.height = box.height + "px"
    frame.style.opacity = box.opacity
    frame.style.transform = "translate3d(" + (box.x - box.width/2) + "px," +
      (box.y - box.height/2) + "px,0) rotate(" + turn + "deg)"
    return moving
  }
  function reset() {
    select(null)
    frame.style.opacity = box.opacity = 0
  }
  return { select, draw, reset }
}

customElements.define("sea-user-cursor", class extends HTMLElement {
  connectedCallback() {
    const root = document.documentElement
    const arrow = this.querySelector("svg")
    const label = this.querySelector("span")
    // Dashboard controls keep the named pointer, including on hover.
    const aim = this.closest(".application") ? null : reticle(this)
    const controller = new AbortController()
    const options = { signal:controller.signal, capture:true, passive:true }
    let active = false, pressed = false, target = null
    let px = 0, py = 0, lx = 0, ly = 0, angle = 0, tilt = 0, scale = 1
    let frame = 0, previous = 0, labelWidth = label.offsetWidth
    let left = false, above = false

    function wake() {
      if (active && !frame) frame = requestAnimationFrame(paint)
    }
    function paint(now) {
      frame = 0
      const dt = Math.min(64, now - previous || 16.67)
      previous = now
      const dx = px - lx, dy = py - ly
      const distance = Math.hypot(dx, dy)
      const follow = reduce.matches ? 0 : Math.exp(-dt / 45)
      const tracking = aim?.draw(px, py, pressed, follow)
      const lag = Math.min(follow, 13 / (distance || 1))
      lx = px - dx * lag
      ly = py - dy * lag

      // Rotate around the tip. It stays on the real click position even
      // when the label trails behind during a fast movement.
      const heading = Math.atan2(dy, dx) * 180 / Math.PI + 149
      const turn = (heading + 540) % 360 - 180
      const weight = reduce.matches ? 0 : Math.min(1, distance / 46)
      angle += (turn * weight - angle) * (1 - follow)
      tilt += (Math.sign(dx) * 8 * weight - tilt) * (1 - follow)
      scale += ((pressed ? .92 : 1) - scale) * (1 - follow)
      arrow.style.transform = "translate3d(" + (px-2.5) + "px," + (py-2.5) +
        "px,0) rotate(" + (angle-14) + "deg) scale(" + scale + ")"

      // Switch sides before reaching an edge. Leave a little hysteresis so
      // that slow movements near the boundary do not make the name flicker.
      left = px + labelWidth + (left ? 57 : 38) > innerWidth
      above = py + (above ? 72 : 54) > innerHeight
      const x = left ? Math.min(lx-22, px-17) - labelWidth : Math.max(lx+22, px+17)
      const y = above ? Math.min(ly-36, py-32) : Math.max(ly+11, py+7)
      label.style.transform = "translate3d(" + x + "px," + y + "px,0) rotate(" + tilt + "deg) scale(" + scale + ")"
      if (!reduce.matches && (tracking || distance > .08 || Math.abs(angle) > .05 ||
          Math.abs(tilt) > .05 || Math.abs(scale - (pressed ? .92 : 1)) > .001)) wake()
    }

    const hide = () => {
      if (!active) return
      active = pressed = false
      aim?.reset()
      root.removeAttribute("data-sea-cursor")
      this.removeAttribute("data-on")
      cancelAnimationFrame(frame)
      frame = previous = angle = tilt = 0
      scale = 1
      target = null
    }
    const move = event => {
      if (event.pointerType !== "mouse" || !mouse.matches || !(event.target instanceof Element) ||
          root.hasAttribute("data-dragging")) return hide()
      if (target !== event.target) {
        if (event.target.closest(nativeTargets)) return hide()
        target = event.target
        aim?.select(target)
      }
      px = event.clientX
      py = event.clientY
      pressed = !!(event.buttons & 1)
      if (!active) {
        active = true
        previous = performance.now()
        lx = px
        ly = py
        this.setAttribute("data-on", "")
        root.setAttribute("data-sea-cursor", "")
      }
      wake()
    }
    for (const type of ["pointermove", "pointerover", "pointerdown", "pointerup"]) {
      document.addEventListener(type, move, options)
    }
    document.addEventListener("pointerout", event => { if (!event.relatedTarget) hide() }, options)
    document.addEventListener("scroll", () => {
      if (!active) return
      const under = document.elementFromPoint(px, py)
      if (!under || under.closest(nativeTargets)) return hide()
      target = under
      aim?.select(target)
      wake()
    }, options)
    for (const type of ["pointercancel", "dragstart", "visibilitychange"]) {
      document.addEventListener(type, hide, options)
    }
    window.addEventListener("blur", hide, { signal:controller.signal })
    window.addEventListener("resize", wake, options)
    mouse.addEventListener("change", hide, options)
    reduce.addEventListener("change", wake, options)
    const size = new ResizeObserver(() => {
      labelWidth = label.offsetWidth
      wake()
    })
    size.observe(label)
    this.dispose = () => {
      hide()
      controller.abort()
      size.disconnect()
    }
  }
  disconnectedCallback() { this.dispose?.() }
})
