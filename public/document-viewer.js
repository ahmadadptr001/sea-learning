// The WASM reader owns the controls. This element owns a single rendered page
// plus its selectable text layer. PDF.js and its worker are loaded on demand.
const assets = "/vendor/pdfjs/"
const getRenderer = async () => {
  const pdf = await import(assets + "pdf.min.mjs")
  pdf.GlobalWorkerOptions.workerSrc = assets + "pdf.worker.min.mjs"
  return pdf
}

function node(tag, className, label) {
  const el = document.createElement(tag)
  if (className) el.className = className
  if (label) el.textContent = label
  return el
}

class SeaDocument extends HTMLElement {
  static observedAttributes = ["data-src", "data-page", "data-zoom", "data-quotes"]
  #abort
  #task
  #engine
  #doc
  #page
  #layer
  #painting
  #generation = 0
  #resize
  #timer
  #frame
  #width
  #height
  #scroller
  #slice
  #viewport
  #paper
  #selectTimer
  #bubble
  #anchor

  connectedCallback() {
    this.#scroller = this.closest(".canvas")
    this.#scroller.addEventListener("scroll", this.#scroll, { passive: true })
    if (this.hasAttribute("data-annotate")) {
      this.addEventListener("mouseup", this.#selection)
      this.addEventListener("keyup", this.#selection)
      document.addEventListener("selectionchange", this.#selectLater)
    }
    this.#resize = new ResizeObserver(() => {
      const width = this.clientWidth
      const height = this.#slideHeight()
      if (width === this.#width && height === this.#height) return
      this.#width = width
      this.#height = height
      if (this.#doc && width) this.#schedule(90)
    })
    this.#resize.observe(this)
    if (this.hasAttribute("data-slides")) this.#resize.observe(this.#scroller)
    this.#open()
  }

  disconnectedCallback() {
    this.#resize?.disconnect()
    this.#scroller?.removeEventListener("scroll", this.#scroll)
    this.removeEventListener("mouseup", this.#selection)
    this.removeEventListener("keyup", this.#selection)
    document.removeEventListener("selectionchange", this.#selectLater)
    clearTimeout(this.#selectTimer)
    this.#close()
  }

  attributeChangedCallback(name, oldValue, value) {
    if (!this.isConnected || !this.#resize || value === oldValue) return
    if (name === "data-src") this.#open()
    else if (name === "data-quotes") {
      const changed = this.#paper?.dataset.page === String(1 + Number(this.dataset.page))
      this.#highlight(changed && this.hasAttribute("data-offset"))
    }
    else if (this.#doc) this.#schedule()
  }

  #cancel() {
    this.#dismiss()
    this.#generation++
    this.#layer?.cancel()
    this.#layer = null
    this.#painting?.cancel()
    this.#painting = null
    this.#slice = null
    this.#viewport = null
    clearTimeout(this.#timer)
    cancelAnimationFrame(this.#frame)
    this.#frame = null
  }

  #close() {
    this.#cancel()
    this.#abort?.abort()
    this.#task?.destroy().catch(() => {})
    this.#task = null
    this.#doc = null
    this.#page = null
    this.#paper = null
  }

  #status(text, error = false) {
    const line = node("div", "document-status")
    line.setAttribute("role", error ? "alert" : "status")
    line.append(node("p", "", text))
    if (error) {
      const retry = node("button", "btn outline", "Coba lagi")
      retry.type = "button"
      retry.onclick = () => this.#open()
      line.append(retry)
    }
    this.replaceChildren(line)
    this.setAttribute("aria-busy", String(!error))
  }

  async #open() {
    this.#close()
    const source = this.dataset.src
    if (!source) return
    const abort = this.#abort = new AbortController()
    const { signal } = abort
    this.#status(this.hasAttribute("data-office") ? "Menyiapkan dokumen…" : "Membuka PDF…")
    let message
    try {
      const [res, engine] = await Promise.all([
        fetch(source + "?info=1", { signal, credentials: "same-origin" }),
        getRenderer(),
      ])
      if (!res.ok) {
        message = (await res.json()).message
        throw new Error(message)
      }
      const info = await res.json()
      if (signal.aborted) return
      this.#engine = engine
      const task = this.#task = engine.getDocument({
        url: source,
        cMapUrl: assets + "cmaps/",
        cMapPacked: true,
        standardFontDataUrl: assets + "standard_fonts/",
        wasmUrl: assets + "wasm/",
        isEvalSupported: false,
        enableXfa: false,
        rangeChunkSize: 262144,
      })
      const doc = await task.promise
      if (signal.aborted) return
      this.#doc = doc
      this.dataset.pages = doc.numPages
      this.dataset.start = Math.min(info.start || 0, doc.numPages - 1)
      this.dataset.sheets = JSON.stringify(info.sheets?.length === doc.numPages ? info.sheets : [])
      this.dispatchEvent(new Event("change", { bubbles: true }))
      this.#schedule()
    } catch (e) {
      if (signal.aborted) return
      this.#close()
      if (e.name === "PasswordException") message = "PDF dilindungi sandi. Minta salinan yang dapat dibuka kepada guru."
      this.#status(message || "Dokumen gagal dimuat. Periksa berkas dan koneksi internet.", true)
    }
  }

  #schedule(delay = 0) {
    clearTimeout(this.#timer)
    this.#timer = setTimeout(() => this.#render(), delay)
  }

  #slideHeight() {
    if (!this.hasAttribute("data-slides")) return Infinity
    const style = getComputedStyle(this.#scroller)
    return Math.max(1, this.#scroller.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom))
  }

  async #render() {
    const doc = this.#doc
    const width = this.clientWidth
    if (!doc || !width) return
    this.#cancel()
    const generation = this.#generation
    this.setAttribute("aria-busy", "true")
    try {
      const number = Math.min(doc.numPages, 1 + Number(this.dataset.page || 0))
      const page = await doc.getPage(number)
      if (generation !== this.#generation) return
      const base = page.getViewport({ scale: 1 })
      const zoom = Number(this.dataset.zoom || 100) / 100
      const fit = Math.min(width, this.hasAttribute("data-wide") ? 1600 : 1040)
      const fitted = Math.min(fit / base.width, this.#slideHeight() / base.height)
      const scale = Math.min(fitted * zoom, 1_000_000 / Math.max(base.width, base.height))
      const viewport = page.getViewport({ scale })
      if (this.#page !== page) {
        this.#page?.cleanup()
        this.#scroller.scrollTo(0, 0)
      }
      this.#width = width
      this.#page = page
      this.#viewport = viewport
      const paper = this.#paper = node("div", "pdf-page")
      paper.dataset.page = number
      paper.style.width = viewport.width + "px"
      paper.style.height = viewport.height + "px"
      paper.style.setProperty("--total-scale-factor", viewport.scale * viewport.userUnit)
      const text = node("div", "textLayer")
      paper.append(text)
      this.replaceChildren(paper)
      const painting = this.#paint()
      const layer = this.#layer = new this.#engine.TextLayer({
        textContentSource: page.streamTextContent(),
        container: text,
        viewport,
      })
      // Image-only pages and unusual fonts must still display their canvas.
      const selectable = layer.render().catch(() => {})
      await Promise.all([painting, selectable])
      if (generation !== this.#generation) return
      this.#highlight()
      this.setAttribute("aria-busy", "false")
    } catch (e) {
      if (generation !== this.#generation || e.name === "RenderingCancelledException") return
      this.#status("Halaman ini gagal ditampilkan.", true)
    }
  }

  // Very long worksheets and enlarged pages can exceed a browser's canvas
  // limits. Rasterize a window around the visible region at screen resolution.
  #scroll = () => {
    if (!this.#slice || this.#frame) return
    this.#frame = requestAnimationFrame(() => {
      this.#frame = null
      if (!this.#viewport || !this.#slice) return
      this.#paint().catch(e => {
        if (e.name !== "RenderingCancelledException" && this.#doc) this.#schedule(100)
      })
    })
  }

  async #paint() {
    const paper = this.#paper
    const viewport = this.#viewport
    const box = this.#scroller.getBoundingClientRect()
    const bounds = paper.getBoundingClientRect()
    const ratio = Math.min(Math.max(window.devicePixelRatio, 1.5), 3)
    const width = Math.ceil(viewport.width)
    const height = Math.ceil(viewport.height)
    let left = 0, top = 0, right = width, bottom = height
    if (width * height * ratio ** 2 > 13_000_000 || Math.max(width, height) * ratio > 8192) {
      const x = Math.max(0, box.left - bounds.left)
      const y = Math.max(0, box.top - bounds.top)
      const prev = this.#slice
      if (prev && (prev.left === 0 || prev.left < x - 96) && (prev.top === 0 || prev.top < y - 96)
        && (prev.right === width || prev.right > x + box.width + 96)
        && (prev.bottom === height || prev.bottom > y + box.height + 96)) return
      left = Math.floor(Math.max(0, x - 480))
      top = Math.floor(Math.max(0, y - 480))
      right = Math.ceil(Math.min(width, x + box.width + 480))
      bottom = Math.ceil(Math.min(height, y + box.height + 480))
      if (right <= left || bottom <= top) return
      this.#slice = { left, top, right, bottom }
    }
    const w = right - left, h = bottom - top
    const dpi = Math.min(ratio, Math.sqrt(13_000_000 / (w * h)), 8192 / Math.max(w, h))
    this.#painting?.cancel()
    const canvas = node("canvas")
    canvas.setAttribute("aria-hidden", "true")
    canvas.width = Math.ceil(w * dpi)
    canvas.height = Math.ceil(h * dpi)
    Object.assign(canvas.style, { width: w + "px", height: h + "px", left: left + "px", top: top + "px" })
    const painting = this.#painting = this.#page.render({
      canvas, viewport,
      transform: [dpi, 0, 0, dpi, -left * dpi, -top * dpi],
    })
    try {
      await painting.promise
    } catch (e) {
      if (e.name === "RenderingCancelledException") return
      throw e
    }
    if (painting !== this.#painting) return
    const old = paper.querySelector("canvas")
    if (old) {
      old.replaceWith(canvas)
      old.width = old.height = 0
    } else paper.prepend(canvas)
  }

  // Selection handles on touch screens can move after touchend.
  #selectLater = () => {
    clearTimeout(this.#selectTimer)
    this.#selectTimer = setTimeout(this.#selection, 120)
  }

  #selection = () => {
    clearTimeout(this.#selectTimer)
    if (document.querySelector("#annotate[open]")) return
    const text = this.#paper?.querySelector(".textLayer")
    const selection = document.getSelection()
    const range = selection?.rangeCount ? selection.getRangeAt(0) : null
    if (!range || range.collapsed || !text?.contains(range.commonAncestorContainer)) {
      if (!this.hasAttribute("data-offset")) return
      delete this.dataset.offset
    } else {
      const prefix = document.createRange()
      prefix.selectNodeContents(text)
      prefix.setEnd(range.startContainer, range.startOffset)
      this.dataset.offset = prefix.toString().replace(/\s/g, "").length
    }
    this.dispatchEvent(new Event("input", { bubbles: true }))
  }

  #dismiss = () => {
    this.#bubble?.remove()
    this.#bubble = null
    this.#anchor = null
    window.removeEventListener("scroll", this.#positionBubble, true)
    window.removeEventListener("resize", this.#positionBubble)
  }

  #positionBubble = event => {
    const bubble = this.#bubble
    if (!bubble || event?.target === bubble) return
    if (!this.#anchor?.isConnected) return this.#dismiss()
    const rect = this.#anchor.getBoundingClientRect()
    const frame = this.#scroller.getBoundingClientRect()
    if (rect.bottom < Math.max(0, frame.top) || rect.top > Math.min(innerHeight, frame.bottom) ||
        rect.left > frame.right || rect.right < frame.left) return this.#dismiss()
    // Keep all lines of a short, wrapped quotation visible above the comment.
    const lines = Array.from(this.#anchor.parentElement.children, el => el.getBoundingClientRect())
    const top = Math.min(...lines.map(line => line.top))
    const bottom = Math.max(...lines.map(line => line.bottom))
    const w = bubble.offsetWidth, h = bubble.offsetHeight
    let y = bottom + 8
    if (y + h + 10 > innerHeight) y = top >= h + 18 ? top - h - 8 : rect.bottom + 8
    bubble.style.left = Math.max(10, Math.min(rect.left, innerWidth - w - 10)) + "px"
    bubble.style.top = Math.max(10, Math.min(y, innerHeight - h - 10)) + "px"
  }

  #showNote(mark, keyboard = false) {
    const cards = this.#scroller.querySelectorAll(".page-notes .page-note")
    const indexes = mark.dataset.notes.split(",").map(Number)
    if (!cards[indexes[0]]) return
    this.#dismiss()
    if (!("showPopover" in HTMLElement.prototype)) {
      cards[indexes[0]].scrollIntoView({ block: "nearest" })
      return
    }
    const bubble = this.#bubble = node("div", "quote-bubble")
    bubble.popover = "auto"
    bubble.setAttribute("role", "group")
    bubble.setAttribute("aria-label", "Komentar pada kutipan")
    const close = node("button", "ib", "×")
    close.type = "button"
    close.setAttribute("aria-label", "Tutup komentar")
    close.onclick = () => bubble.hidePopover()
    bubble.append(close)
    for (const index of indexes) {
      const content = cards[index]?.querySelector(".note-box")
      if (content) {
        const copy = content.cloneNode(true)
        const remove = copy.querySelector(".delete-comment")
        if (remove) remove.onclick = () => {
          bubble.hidePopover()
          content.querySelector(".delete-comment")?.click()
        }
        bubble.append(copy)
      }
    }
    const trigger = mark.parentElement.querySelector("button")
    bubble.addEventListener("toggle", e => {
      if (e.newState !== "closed" || this.#bubble !== bubble) return
      this.#dismiss()
      if (keyboard && document.activeElement === document.body) trigger?.focus({ preventScroll: true })
    })
    bubble.addEventListener("keydown", e => e.stopPropagation())
    this.append(bubble)
    bubble.showPopover()
    this.#anchor = mark
    if (keyboard) {
      mark.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "instant" })
      close.focus({ preventScroll: true })
    }
    window.addEventListener("scroll", this.#positionBubble, true)
    window.addEventListener("resize", this.#positionBubble)
    this.#positionBubble()
  }

  #highlight(reveal = false) {
    const paper = this.#paper
    if (!paper?.isConnected) return
    this.#dismiss()
    paper.querySelector(".quote-highlights")?.remove()
    paper.querySelectorAll(".textLayer [title]").forEach(span => span.removeAttribute("title"))
    paper.onclick = null
    const quotes = JSON.parse(this.dataset.quotes || "[]")
    if (!quotes.length) return
    const overlay = node("div", "quote-highlights")
    const bounds = paper.getBoundingClientRect()
    const walker = document.createTreeWalker(paper.querySelector(".textLayer"), NodeFilter.SHOW_TEXT)
    // PDF text is often split mid-word across multiple spans. Match it without
    // whitespace and map each match back to its exact DOM range.
    const runs = []
    let content = ""
    while (walker.nextNode()) {
      const text = walker.currentNode
      const compact = text.data.replace(/\s/g, "")
      if (!compact) continue
      runs.push({ text, start: content.length, end: content.length + compact.length })
      content += compact
    }
    function position(index) {
      const run = runs.find(r => r.end > index)
      let offset = 0, count = run.start
      while (offset < run.text.length) {
        if (!/\s/.test(run.text.data[offset]) && count++ === index) break
        offset++
      }
      return [run.text, offset]
    }
    const anchors = new Map()
    quotes.forEach(([quote, offset], i) => {
      const compact = quote.replace(/\s/g, "")
      if (!compact) return
      // Older comments have no anchor. Fall back to the quote when the
      // converter or fonts change the reading order of the text layer.
      const index = Number.isInteger(offset) && content.startsWith(compact, offset)
        ? offset : content.indexOf(compact)
      if (index === -1) return
      const key = index + ":" + compact.length
      if (!anchors.has(key)) anchors.set(key, { quote, compact, index, notes: [] })
      anchors.get(key).notes.push(i)
    })
    let latest
    for (const { quote, compact, index, notes } of anchors.values()) {
      const range = document.createRange()
      const [start, from] = position(index)
      const [end, to] = position(index + compact.length - 1)
      range.setStart(start, from)
      range.setEnd(end, to + 1)
      for (const run of runs) {
        if (run.start >= index + compact.length) break
        if (run.end > index) run.text.parentElement.title = "Klik sorotan untuk membaca komentar"
      }
      const group = node("span")
      for (const rect of range.getClientRects()) {
        if (!rect.width || !rect.height) continue
        const mark = node("i")
        mark.dataset.notes = notes.join(",")
        Object.assign(mark.style, {
          left: rect.left - bounds.left + "px", top: rect.top - bounds.top + "px",
          width: rect.width + "px", height: rect.height + "px",
        })
        if (!group.childElementCount) {
          const button = node("button")
          button.type = "button"
          button.setAttribute("aria-label", "Lihat komentar untuk “" + quote + "”")
          button.onclick = e => {
            e.stopPropagation()
            this.#showNote(mark, true)
          }
          mark.append(button)
        }
        group.append(mark)
        if (notes.includes(quotes.length - 1)) latest = mark
      }
      overlay.append(group)
    }
    paper.append(overlay)
    // Leave the selectable PDF text above highlights. Hit-test taps without
    // blocking a new selection that crosses an existing annotation.
    paper.onclick = e => {
      if (!document.getSelection()?.isCollapsed) return
      for (const mark of overlay.querySelectorAll("i")) {
        const r = mark.getBoundingClientRect()
        if (e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) {
          this.#showNote(mark)
          break
        }
      }
    }
    if (reveal && latest) requestAnimationFrame(() => {
      if (latest.isConnected) this.#showNote(latest)
    })
  }
}

// Register after hydration so the page's dynamic DOM never collides with SSR.
function activate() {
  if (!customElements.get("sea-document")) customElements.define("sea-document", SeaDocument)
}
if (document.documentElement.hasAttribute("data-hydrated")) activate()
else {
  const observer = new MutationObserver(() => {
    observer.disconnect()
    activate()
  })
  observer.observe(document.documentElement, { attributeFilter: ["data-hydrated"] })
}
