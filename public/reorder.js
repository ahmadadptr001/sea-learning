import { paper, point } from "./paper.js"

const root = document.documentElement
const selector = ".class-order.sortable .class-item,.stack-card.movable,.agenda-entry.movable"
const reduced = matchMedia("(prefers-reduced-motion: reduce)")
const keys = el => Array.from(el.querySelectorAll("[data-card-key]"))
const classes = el => Array.from(el.querySelectorAll(".class-item"))

function commitSidebar(item, over, keyboard) {
  const list = item.closest(".class-order")
  const items = classes(list)
  const index = items.indexOf(over)
  if (index < 0 || item === over || list.getAttribute("aria-busy") === "true") return
  items.splice(items.indexOf(item), 1)
  items.splice(index, 0, item)
  const field = list.querySelector(".order-value")
  field.value = "[" + items.map(a => a.dataset.classId).join(",") + "]"
  field.dispatchEvent(new Event("change", { bubbles:true }))
  if (keyboard) requestAnimationFrame(() => item.focus({ preventScroll: true }))
}

function commitAgenda(item, date, over, keyboard) {
  const calendar = item.closest(".calendar")
  const field = calendar.querySelector(".move-agenda")
  const key = item.dataset.cardKey
  const app = calendar.closest(".application")
  if (!field || !date || app.getAttribute("aria-busy") === "true") return
  const scrollLeft = calendar.querySelector(".calendar-scroll")?.scrollLeft || 0
  const observer = new MutationObserver(() => {
    if (app.getAttribute("aria-busy") !== "false") return
    observer.disconnect()
    const next = app.querySelector(".calendar")
    if (!next) return
    const scroller = next.querySelector(".calendar-scroll")
    if (scroller) scroller.scrollLeft = scrollLeft
    const moved = keys(next).find(card => card.dataset.cardKey === key)
    if (!moved || !keyboard) return
    const group = moved.closest("sea-agenda")
    if (group) {
      group.scrollIntoView({ block:"nearest", inline:"nearest", behavior:"instant" })
      group.open()
      if (moved.hidden) {
        group.page = Math.floor(group.cards.indexOf(moved) / group.limit)
        group.layout(false)
      }
    }
    ;(moved.querySelector(".agenda-sheet") || moved).focus({ preventScroll:!!group })
  })
  observer.observe(app, { attributes:true, attributeFilter:["aria-busy"] })
  setTimeout(() => observer.disconnect(), 15000)
  field.value = JSON.stringify({ key, date, over:over?.dataset.cardKey })
  field.dispatchEvent(new Event("change", { bubbles:true }))
}

function movable(target) {
  if (!(target instanceof Element)) return
  const item = target.closest(selector)
  if (!item || item.closest('.application[aria-busy="true"],.class-order[aria-busy="true"]')) return
  return item
}

document.addEventListener("keydown", e => {
  if (!e.altKey || e.ctrlKey || e.metaKey || root.dataset.dragging) return
  const item = movable(e.target)
  if (!item) return
  const dir = {ArrowLeft:-1, ArrowUp:-1, ArrowDown:1, ArrowRight:1}[e.key]
  if (!dir) return
  const vertical = e.key === "ArrowUp" || e.key === "ArrowDown"
  const list = item.closest(".class-order")
  if (list && !vertical) return
  e.preventDefault()
  const group = list || item.closest("[data-day]")
  const siblings = list ? classes(list) : keys(group)
  const over = siblings[siblings.indexOf(item) + dir]
  if (vertical && !over) return
  if (list) commitSidebar(item, over, true)
  else if (vertical) commitAgenda(item, group.dataset.day, over, true)
  else {
    const to = new Date(group.dataset.day + "T00:00:00Z")
    to.setUTCDate(to.getUTCDate() + dir)
    commitAgenda(item, to.toISOString().slice(0,10), null, true)
  }
}, true)

function classShadow(item, list) {
  const box = item.getBoundingClientRect()
  // Measure the untransformed positions once. Checking the animated rows
  // under the pointer would make two neighbours swap back and forth.
  const rows = classes(list)
  const slots = rows.map(row => row.offsetTop)
  const source = rows.indexOf(item)
  const style = getComputedStyle(item)
  const active = item.hasAttribute("aria-current")
  const avatar = getComputedStyle(item.querySelector(".class-avatar"))
  const shadow = document.createElement("div")
  shadow.className = "class-shadow"
  shadow.setAttribute("aria-hidden", "true")
  shadow.style.setProperty("--row-bg", style.getPropertyValue(active ? "--class-color" : "--surface"))
  shadow.style.setProperty("--row-ink", active ? "white" : style.getPropertyValue("--text"))
  shadow.style.setProperty("--avatar-bg", avatar.backgroundColor)
  shadow.style.setProperty("--avatar-ink", avatar.color)
  shadow.style.width = Math.max(box.width, 192) + "px"
  for (const child of item.children) shadow.append(child.cloneNode(true))
  list.style.setProperty("--slot", slots[source] + "px")
  list.setAttribute("data-moving", "")
  document.body.append(shadow)
  if (shadow.showPopover) {
    shadow.popover = "manual"
    shadow.showPopover()
  }
  return {
    move(x, y, dx, dy) {
      const left = box.left + Math.max(-18, Math.min(18, dx))
      const top = box.top + dy
      shadow.style.transform = "translate3d(" + left + "px," + top + "px,0)"
      const bounds = list.getBoundingClientRect()
      if (x < bounds.left - 16 || x > bounds.right + 16 || y < bounds.top - 20 || y > bounds.bottom + 20) return null
      const anchor = top - bounds.top
      let index = 0
      for (let i = 1; i < slots.length; i++) {
        if (Math.abs(slots[i] - anchor) < Math.abs(slots[index] - anchor)) index = i
      }
      return index === source ? null : rows[index]
    },
    preview(over) {
      const dest = over ? rows.indexOf(over) : source
      list.style.setProperty("--slot", slots[dest] + "px")
      rows.forEach((row, i) => {
        const to = i > source && i <= dest ? i - 1 : i >= dest && i < source ? i + 1 : i
        row.style.setProperty("--row-shift", (slots[to] - slots[i]) + "px")
      })
    },
    release() {
      shadow.remove()
      list.removeAttribute("data-moving")
      list.style.removeProperty("--slot")
      for (const row of rows) row.style.removeProperty("--row-shift")
    },
  }
}

// Suppress only the synthetic click following the drop. A normal press still
// uses the underlying link or opens the full agenda dialog.
function suppressClick(end) {
  const controller = new AbortController()
  const options = { capture:true, signal:controller.signal }
  const block = e => {
    controller.abort()
    if (!e.detail || Math.hypot(end.clientX - e.clientX, end.clientY - e.clientY) > 8) return
    e.preventDefault()
    e.stopImmediatePropagation()
  }
  window.addEventListener("pointerdown", () => controller.abort(), options)
  window.addEventListener("click", block, options)
  setTimeout(() => controller.abort(), 450)
}

let pending
document.addEventListener("pointerdown", start => {
  if (pending || start.button !== 0 || !start.isPrimary || !root.hasAttribute("data-hydrated")) return
  const item = movable(start.target)
  if (!item) return
  const list = item.closest(".class-order")
  const folder = item.closest("sea-agenda")
  if (folder && !folder.hasAttribute("data-open")) return
  const grip = start.target.closest(".agenda-grab,.class-grab")
  if (start.pointerType === "touch" && !grip) return
  const controller = new AbortController()
  const { signal } = controller
  pending = controller
  const day = item.closest("[data-day]")
  const scroll = list?.closest(".sidebar") || item.closest(".calendar-scroll")
  let current = start, origin, effect, target, targetDay, hold, raf, turn, turnTimer
  let label
  const same = e => e.pointerId === start.pointerId

  function begin() {
    if (effect || !item.isConnected) return
    root.dataset.dragging = list ? "class" : "agenda"
    clearTimeout(folder?.leave)
    origin = point(item)
    if (item.hasPointerCapture(start.pointerId) || current.buttons) {
      try { item.setPointerCapture(start.pointerId) } catch { /* drag can continue on window */ }
    }
    effect = list ? classShadow(item, list) : paper(item, origin)
    item.classList.add("drag-source")
    if (!list) {
      label = document.createElement("span")
      label.className = "drop-label"
      label.setAttribute("aria-hidden", "true")
      document.body.append(label)
      if (label.showPopover) {
        label.popover = "manual"
        label.showPopover()
      }
      label.hidden = true
    }
    update()
    raf = requestAnimationFrame(autoScroll)
  }

  function mark(over, dest) {
    if (over === target && dest === targetDay) return
    target?.removeAttribute("data-drop")
    targetDay?.removeAttribute("data-drop")
    target = over
    targetDay = dest
    if (list) effect.preview(over)
    if (over) {
      const siblings = list ? classes(list) : keys(day)
      over.dataset.drop = siblings.indexOf(item) < siblings.indexOf(over) ? "after" : "before"
      if (label) label.textContent = "Urutan ke-" + (siblings.indexOf(over) + 1)
    } else if (dest) {
      dest.dataset.drop = "date"
      const date = new Date(dest.dataset.day + "T00:00:00Z")
      label.textContent = "Pindah ke " + date.toLocaleDateString("id-ID", {
        timeZone:"UTC", weekday:"short", day:"numeric", month:"short",
      })
    }
    if (label) label.hidden = !(dest || over)
  }

  function update() {
    const x = current.clientX, y = current.clientY
    const dx = x - start.clientX, dy = y - start.clientY
    if (list) {
      mark(effect.move(x, y, dx, dy), null)
      return
    }
    effect.move({ x, y:y - 14 }, reduced.matches ? 0 : Math.max(-10, Math.min(10, dx / 10)))
    if (Math.hypot(dx, dy) < 6) {
      mark(null, null)
      return
    }
    const hit = document.elementFromPoint(x, y)
    const over = hit?.closest("[data-card-key]")
    const date = hit?.closest("[data-day]")
    const control = hit?.closest(".fan-controls button")
    if (turn !== control) {
      clearTimeout(turnTimer)
      turn = control
      if (control) turnTimer = setTimeout(() => control.click(), 550)
    }
    if (over && day === date && over !== item) mark(over, null)
    else if (date && date !== day && date.closest(".calendar") === item.closest(".calendar")) mark(null, date)
    else mark(null, null)
    label.style.transform = "translate3d(" + Math.max(80, Math.min(innerWidth - 80, x)) + "px," +
      Math.min(innerHeight - 38, y + 52) + "px,0) translateX(-50%)"
    if (folder) folder.toggleAttribute("data-away", !!targetDay)
  }

  function autoScroll() {
    if (!item.isConnected) return finish(false)
    const { clientX:x, clientY:y } = current
    const delta = (v, min, max) => v < min + 30 ? -9 : v > max - 30 ? 9 : 0
    const box = scroll?.getBoundingClientRect()
    const sx = !list && box ? delta(x, box.left, box.right) : 0
    const sy = list ? delta(y, box.top, box.bottom) : delta(y, 64, innerHeight)
    if (sx) scroll.scrollLeft += sx
    if (sy) {
      if (list) scroll.scrollTop += sy
      else window.scrollBy({top:sy, behavior:"instant"})
    }
    if (sx || sy) update()
    raf = requestAnimationFrame(autoScroll)
  }

  function finish(save) {
    clearTimeout(hold)
    clearTimeout(turnTimer)
    cancelAnimationFrame(raf)
    controller.abort()
    pending = null
    if (!effect) return
    const over = target, dest = targetDay
    const valid = save && item.isConnected && (over || dest)
    mark(null, null)
    item.classList.remove("drag-source")
    folder?.removeAttribute("data-away")
    label?.remove()
    effect.release(valid ? point(over || dest) : origin)
    if (folder && valid) folder.close(true)
    delete root.dataset.dragging
    if (!valid) return
    if (list) commitSidebar(item, over, false)
    else commitAgenda(item, (dest || day).dataset.day, over, false)
  }

  if (grip) hold = setTimeout(begin, 220)
  window.addEventListener("pointermove", e => {
    if (!same(e)) return
    current = e
    if (!effect && Math.hypot(e.clientX - start.clientX, e.clientY - start.clientY) >= 6) begin()
    if (effect) {
      e.preventDefault()
      update()
    }
  }, { capture:true, passive:false, signal })
  window.addEventListener("pointerup", e => {
    if (!same(e)) return
    if (effect) {
      current = e
      update()
      suppressClick(e)
    }
    finish(true)
  }, { capture:true, signal })
  window.addEventListener("pointercancel", e => { if (same(e)) finish(false) }, { signal })
  window.addEventListener("blur", () => finish(false), { signal })
  window.addEventListener("keydown", e => {
    if (e.key !== "Escape") return
    e.preventDefault()
    e.stopImmediatePropagation()
    if (effect) suppressClick(current)
    finish(false)
  }, { capture:true, signal })
}, true)
