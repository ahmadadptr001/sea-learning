// The cards stay in the calendar DOM. A manual popover only lifts them
// above the grid's scroll clip, so links, dialogs and keyboard order survive.
let active
const reduced = matchMedia("(prefers-reduced-motion: reduce)")
const clamp = (x, min, max) => Math.max(min, Math.min(x, max))

class AgendaFolder extends HTMLElement {
  connectedCallback() {
    this.events = new AbortController()
    const { signal } = this.events
    this.addEventListener("pointerenter", e => {
      if (document.documentElement.hasAttribute("data-dragging")) return
      this.dismissed = false
      if (e.pointerType === "mouse") this.open()
    }, { signal })
    this.addEventListener("pointermove", e => {
      if (e.pointerType !== "mouse" || this.dismissed || document.documentElement.hasAttribute("data-dragging")) return
      // WebKit can retain :hover after a dialog closes or a resize, so the
      // next pointer movement over this folder need not send pointerenter.
      if (active !== this) this.open()
      if (active === this && !this.deck.hasAttribute("data-inspect") &&
          performance.now() - this.openedAt > 190 && e.target.closest(".stack-card")) {
        this.deck.setAttribute("data-inspect", "")
      }
    }, { signal })
    this.addEventListener("pointerleave", e => {
      if (e.pointerType !== "mouse" || this.matches(":has(:focus-visible)") || document.documentElement.hasAttribute("data-dragging")) return
      clearTimeout(this.leave)
      this.leave = setTimeout(() => this.close(), 160)
    }, { signal })
    this.addEventListener("focusin", e => {
      if (!this.restoring && e.target.matches(":focus-visible")) this.open()
    }, { signal })
    this.addEventListener("focusout", e => {
      if (!this.contains(e.relatedTarget) && !document.documentElement.hasAttribute("data-dragging")) this.close()
    }, { signal })
    this.addEventListener("click", e => this.clickCard(e), { capture: true, signal })
  }

  disconnectedCallback() {
    this.events.abort()
    this.close(true)
  }

  clickCard(e) {
    const control = e.target.closest(".fan-controls button")
    if (control && active === this) {
      const pages = Math.ceil(this.cards.length / this.limit)
      const direction = control.matches(":first-child") ? -1 : 1
      this.page = (this.page + direction + pages) % pages
      this.layout(true)
      return
    }

    const grip = e.target.closest(".folder-grip")
    if (active !== this) {
      // On a touchscreen the first tap opens the fan, even over the front sheet.
      e.preventDefault()
      e.stopPropagation()
      this.open()
    } else if (grip) {
      // A quick mouse click may land where the sheet was before it lifted.
      if (this.cards.length === 1 && e.detail) this.cards[0].querySelector(".agenda-sheet").click()
      else if (e.detail) {
        this.dismissed = true
        this.close()
      } else this.querySelector(".stack-card:not([hidden]) .agenda-sheet")?.focus()
    } else if (e.target.closest(".agenda-sheet")) {
      this.close(true)
    }
  }

  open() {
    clearTimeout(this.leave)
    if (active === this && !this.closing) return
    active?.close(true)
    this.grip = this.querySelector(".folder-grip")
    this.deck = this.querySelector(".agenda-sheets")
    this.cards = Array.from(this.querySelectorAll(".stack-card"))
    if (!this.deck || !this.cards.length) return
    this.controls = this.querySelector(".fan-controls")
    this.page = 0
    this.openedAt = performance.now()
    active = this
    this.setAttribute("data-open", "")
    this.grip.setAttribute("aria-expanded", "true")
    if (this.deck.showPopover) {
      this.deck.popover = "manual"
      this.deck.showPopover()
    }
    this.watch = new AbortController()
    this.layout(true)
    if (active !== this) return
    const { signal } = this.watch
    document.addEventListener("pointerdown", e => {
      if (!this.contains(e.target)) this.close(true)
    }, { capture: true, signal })
    document.addEventListener("keydown", e => {
      if (e.key === "Escape" && !e.defaultPrevented) {
        e.preventDefault()
        const returnFocus = this.contains(document.activeElement)
        this.dismissed = true
        this.close(true)
        if (returnFocus) {
          this.restoring = true
          this.grip.focus({ preventScroll: true })
          this.restoring = false
        }
      }
    }, { signal })
    const place = () => {
      if (this.frame) return
      this.frame = requestAnimationFrame(() => {
        this.frame = 0
        if (!this.closing) this.layout(false)
      })
    }
    window.addEventListener("resize", place, { signal })
    window.addEventListener("scroll", place, { capture: true, passive: true, signal })
    reduced.addEventListener("change", place, { signal })
  }

  layout(animate) {
    const box = this.getBoundingClientRect()
    const vw = document.documentElement.clientWidth
    const vh = window.innerHeight
    if (box.bottom <= 0 || box.top >= vh || box.left >= vw || box.right <= 0) {
      this.close(true)
      return
    }
    const count = this.cards.length
    const limit = vw >= 900 ? 5 : 3
    if (limit !== this.limit) this.page = 0
    this.limit = limit
    const start = this.page * limit
    const visible = Math.min(count - start, limit)
    const center = (visible - 1) / 2
    // Even at 320px, leave the centre of both outer cards tappable.
    const width = visible === 1 ? Math.min(242, vw - 44) : Math.min(222, vw * (visible === 2 ? .52 : .41))
    const height = Math.min(vh - 60, vw < 500 ? 196 : 210)
    // Overlapping arcs meet at the pocket. Shift the arc as a whole at a
    // viewport edge instead of clipping the outer cards or stacking rows.
    const margin = vw < 500 ? 23 : 34
    const step = visible === 1 ? 0 : Math.min(width * .78, (vw - margin * 2 - width) / (visible - 1))
    const half = width / 2 + center * step + margin
    const origin = box.left + box.width / 2
    const shift = clamp(origin, half, vw - half) - origin
    const style = this.deck.style
    style.left = box.left + "px"
    style.top = box.top + "px"
    style.width = box.width + "px"
    style.height = box.height + "px"
    style.setProperty("--sheet-w", width + "px")
    style.setProperty("--sheet-h", height + "px")
    style.setProperty("--control-x", (clamp(origin, 80, vw - 80) - origin) + "px")
    if (this.controls) {
      this.controls.hidden = count <= limit
      const range = (start + 1) + (visible > 1 ? "–" + (start + visible) : "") + " / " + count
      const label = this.controls.querySelector("span")
      if (label.textContent !== range) label.textContent = range
    }
    this.folded = "translate3d(-50%," + (box.height * .84 - height) / 2 + "px,0) " +
      "scale(" + box.width * .84 / width + "," + box.height * .84 / height + ")"
    this.cards.forEach((card, index) => {
      const i = index - start
      card.hidden = i < 0 || i >= visible
      if (card.hidden) return
      const offset = i - center
      const side = center ? offset / center : 0
      const x = shift + offset * step
      const tilt = side * (vw < 500 ? 7 : 11)
      const arc = visible === 1 ? 4 : visible === 2 ? 16 : (vw < 500 ? 36 : 54) * (1 - side * side)
      const y = Math.max(34 - box.top, Math.min(vh - box.top - 28, box.height * .65) - height - arc)
      card.toggleAttribute("data-right", offset > 0)
      card.style.setProperty("--x", x + "px")
      card.style.setProperty("--y", y + "px")
      card.style.setProperty("--tilt", tilt + "deg")
      card.style.setProperty("--depth", Math.round(6 - 2 * Math.abs(offset)))
      if (!animate || reduced.matches) return
      // Lift out of the pocket first, then turn and spread. Each sheet
      // settles independently with a small overshoot at the end.
      const at = (dx, dy, angle, scale) => "translate3d(calc(-50% + " + dx + "px)," +
        dy + "px,0) rotate(" + angle + "deg) scale(" + scale + ")"
      card.animate([
        { transform: this.folded },
        { transform: at(x * .16, y * .73, tilt * .18, .81), offset: .36 },
        { transform: at(x * 1.025, y - 5, tilt * 1.06, 1.01), offset: .78 },
        { transform: at(x, y, tilt, 1) },
      ], { duration: 460, delay: i * 38, easing: "cubic-bezier(.24,.68,.26,1)", fill: "backwards" })
    })
    // WebKit can keep earlier CSS transitions alive when the OS preference
    // changes in the middle of a fold.
    if (reduced.matches) this.getAnimations({ subtree: true }).forEach(a => a.cancel())
  }

  close(immediate = false) {
    clearTimeout(this.leave)
    if (active !== this) return
    if (!immediate && !reduced.matches) {
      if (this.closing) return
      this.closing = true
      for (const card of this.cards) {
        if (!card.hidden) card.animate([{}, { transform: this.folded }],
          { duration: 210, easing: "cubic-bezier(.6,0,.5,1)", fill: "forwards" })
      }
      this.finish = setTimeout(() => this.close(true), 215)
      return
    }
    active = null
    this.closing = false
    this.watch.abort()
    clearTimeout(this.finish)
    cancelAnimationFrame(this.frame)
    this.frame = 0
    this.grip.setAttribute("aria-expanded", "false")
    if (this.deck.hasAttribute("popover")) {
      if (this.deck.matches(":popover-open")) this.deck.hidePopover()
      this.deck.removeAttribute("popover")
    }
    this.removeAttribute("data-open")
    this.deck.removeAttribute("style")
    this.deck.removeAttribute("data-inspect")
    if (this.controls) this.controls.hidden = true
    for (const card of this.cards) {
      card.getAnimations().forEach(a => a.cancel())
      card.hidden = false
      card.removeAttribute("data-right")
      card.removeAttribute("style")
    }
  }
}

customElements.define("sea-agenda", AgendaFolder)
