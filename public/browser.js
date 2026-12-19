// Apply the per-account desktop width while the WASM bundle is still loading.
// The hydrated dashboard owns all later changes, including mobile navigation.
try {
  const app = document.querySelector(".application[data-sidebar-key]")
  if (app && !document.documentElement.hasAttribute("data-hydrated") &&
      localStorage.getItem(app.dataset.sidebarKey) === "1") {
    app.classList.add("folded")
    app.querySelector(".hamburger")?.setAttribute("aria-expanded", "false")
  }
} catch { /* Storage may be disabled. The default layout is still usable. */ }

// The browser can autofill and submit an SSR form before Leptos is ready.
// Replay one explicit submission, never a stored copy of the credentials.
function guardAccountForm(accountForm) {
  if (!accountForm || document.documentElement.hasAttribute("data-hydrated")) return
  const pending = new AbortController()
  const cancel = () => accountForm.removeAttribute("aria-busy")
  accountForm.addEventListener("submit", event => {
    event.preventDefault()
    event.stopImmediatePropagation()
    // A password suggested after loading still needs the user's approval.
    if (accountForm.id !== "sign-up" || accountForm.elements.password.value) {
      accountForm.setAttribute("aria-busy", "true")
    }
  }, { capture: true, signal: pending.signal })
  accountForm.addEventListener("input", cancel, { signal: pending.signal })
  const ready = new MutationObserver(() => {
    ready.disconnect()
    pending.abort()
    if (accountForm.isConnected && accountForm.getAttribute("aria-busy") === "true") {
      cancel()
      accountForm.requestSubmit()
    }
  })
  ready.observe(document.documentElement, { attributes: true, attributeFilter: ["data-hydrated"] })
  accountForm.querySelector("button[type=submit]").disabled = false
}
guardAccountForm(document.querySelector(".login-box > form"))

// A restored page can predate a login, logout or a change of account.
window.addEventListener("pageshow", event => {
  if (event.persisted) window.location.reload()
})

// Use native dialogs so keyboard focus stays inside the active form.
document.addEventListener("close", event => {
  if (event.target instanceof HTMLDialogElement) event.target.querySelector("form[data-sensitive]")?.reset()
}, true)
document.addEventListener("click", event => {
  const node = event.target
  for (const menu of document.querySelectorAll("details.menu[open]")) {
    if (!menu.querySelector("summary").contains(node) && !node.closest("[data-keep-menu]")) menu.open = false
  }
  if (node instanceof HTMLDialogElement && node.open) {
    const rect = node.getBoundingClientRect()
    if (event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom) node.close()
  }
})
// XMLHttpRequest exposes per-file upload progress and cancellation. Leptos
// receives only canonical file receipts after every transfer in a batch ends.
function uploadBatch(input, files) {
  if (!files.length || input.disabled) return
  const panel = document.getElementById("uploads")
  const result = input.parentElement.querySelector(".upload-output")
  const classroom = input.dataset.upload
  const task = input.dataset.answer
  const limit = Number(input.dataset.maxBytes)
  const endpoint = task ? "/api/jawaban/" + classroom + "/" + task : "/api/unggah/" + classroom
  const slots = task ? Math.max(0, 20 - input.closest(".submit-card").querySelectorAll(".file-entry").length) : Infinity
  let queuing = true
  const rows = []
  function update() {
    if (queuing) return
    // Keep the queue bounded while antivirus checks finish. A rejected file
    // never blocks successful answer attachments from reaching the draft.
    queuing = true
    for (const item of rows) {
      if (task && rows.filter(r => r.xhr).length >= 2) break
      if (item.queued) item.send()
    }
    queuing = false
    const active = rows.filter(r => r.xhr || r.queued)
    const errors = rows.filter(r => r.failed)
    const pending = active.length + (task ? 0 : errors.filter(r => r.retryable).length)
    heading.textContent = active.length ? "Mengunggah " + active.length + " berkas" :
      errors.length ? errors.length + " unggahan gagal" : "Unggahan selesai"
    if (!pending && !batch.dataset.complete) {
      batch.dataset.complete = "true"
      input.disabled = false
      input.removeAttribute("aria-busy")
      if (result.isConnected) {
        const receipts = rows.map(r => r.receipt).filter(Boolean)
        if (receipts.length) {
          result.value = JSON.stringify(receipts)
          result.dispatchEvent(new Event("change", { bubbles: true }))
        }
      } else {
        heading.textContent = "Halaman berubah. Lampirkan ulang berkas."
      }
      setTimeout(() => {
        batch.remove()
        panel.hidden = !panel.childElementCount
      }, errors.length ? 30000 : 3200)
    }
  }
  function element(parent, tag, text, className) {
    const el = document.createElement(tag)
    if (text) el.textContent = text
    if (className) el.className = className
    parent.append(el)
    return el
  }
  const batch = element(panel, "section", "", "transfer")
  const bar = element(batch, "header")
  const heading = element(bar, "strong")
  const minimize = element(bar, "button", "×", "ib")
  minimize.type = "button"
  minimize.ariaLabel = "Tutup panel unggahan"
  const list = element(batch, "div")
  minimize.onclick = () => {
    if (batch.dataset.complete) {
      batch.remove()
      panel.hidden = !panel.childElementCount
    } else {
      list.hidden = !list.hidden
      minimize.textContent = list.hidden ? "+" : "×"
      minimize.ariaLabel = list.hidden ? "Perluas panel unggahan" : "Tutup panel unggahan"
    }
  }
  panel.hidden = false
  input.disabled = true
  input.setAttribute("aria-busy", "true")
  for (const file of files) {
    const row = element(list, "div", "", "transfer-row")
    const content = element(row, "div", "", "grow")
    const name = element(content, "strong", file.name, "cut")
    name.title = file.name
    const progress = element(content, "progress")
    progress.ariaLabel = file.name
    progress.max = 100
    progress.value = 0
    const label = element(content, "small", "Menunggu…")
    const retry = element(row, "button", "Coba lagi", "link")
    const cancel = element(row, "button", "×", "ib")
    cancel.ariaLabel = "Batalkan " + file.name
    retry.hidden = true
    const item = { failed: false, queued: true, send }
    rows.push(item)
    function fail(message, retryable = true) {
      item.xhr = null
      item.failed = true
      item.retryable = retryable
      retry.hidden = !retryable
      cancel.ariaLabel = "Tutup " + file.name
      label.textContent = message
      label.className = "red"
      update()
    }
    function send() {
      item.queued = false
      retry.hidden = true
      item.failed = false
      progress.value = 0
      label.className = ""
      label.textContent = "0%"
      cancel.ariaLabel = "Batalkan " + file.name
      if (file.size === 0) return fail("Berkas kosong.", false)
      if (limit && file.size > limit) return fail("Setiap berkas jawaban maksimal 10 MB.", false)
      if (task && files.length > slots) return fail(slots > 0 ? "Sisa ruang untuk " + slots + " lampiran." : "Maksimal 20 lampiran. Hapus lampiran lain terlebih dahulu.", false)
      const xhr = item.xhr = new XMLHttpRequest()
      xhr.open("POST", endpoint)
      xhr.setRequestHeader("x-lumina", "1")
      xhr.responseType = "json"
      xhr.upload.onprogress = event => {
        if (event.lengthComputable) {
          progress.value = Math.round(100 * event.loaded / event.total)
          label.textContent = progress.value === 100 ? (task ? "Memindai berkas…" : "Memproses…") : progress.value + "%"
        }
      }
      xhr.onerror = () => fail("Koneksi terputus")
      xhr.onload = () => {
        if (xhr.status !== 200 || !xhr.response?.key) {
          fail(xhr.response?.message || (xhr.status === 413 ? "Berkas terlalu besar" : "Gagal mengunggah"), xhr.status >= 500 || !xhr.status)
          return
        }
        item.receipt = xhr.response
        item.xhr = null
        label.textContent = "Selesai"
        progress.value = 100
        cancel.hidden = true
        update()
      }
      const data = new FormData()
      data.append("file", file)
      xhr.send(data)
    }
    cancel.onclick = () => {
      item.queued = false
      item.xhr?.abort()
      item.xhr = null
      item.failed = false
      row.remove()
      update()
      if (!list.childElementCount) {
        batch.remove()
        panel.hidden = !panel.childElementCount
      }
    }
    retry.onclick = () => {
      if (batch.dataset.complete) {
        if (!input.isConnected || input.disabled) {
          label.textContent = input.isConnected ? "Tunggu unggahan lain selesai." : "Buka kembali tugas dan lampirkan ulang berkas."
          return
        }
        cancel.click()
        uploadBatch(input, [file])
      } else {
        item.queued = true
        update()
      }
    }
  }
  queuing = false
  update()
}
document.addEventListener("change", event => {
  const input = event.target
  if (input.matches("input[type=file][data-upload]")) {
    uploadBatch(input, Array.from(input.files))
    input.value = ""
  }
})
for (const type of ["dragover", "dragleave", "drop"]) {
  document.addEventListener(type, event => {
    const zone = event.target.closest("[data-dropzone]")
    if (!zone || !event.dataTransfer?.types.includes("Files")) return
    event.preventDefault()
    zone.classList.toggle("drop-active", type === "dragover")
    if (type === "drop") {
      const input = document.getElementById(zone.dataset.dropzone)
      if (input && !input.disabled) uploadBatch(input, Array.from(event.dataTransfer.files))
    }
  })
}
document.addEventListener("submit", event => {
  const form = event.target
  if (!form.matches("[data-document]")) return
  event.preventDefault()
  const fields = new FormData(form)
  const name = fields.get("title").trim().replace(/\.txt$/i, "")
  const content = fields.get("body").trim()
  if (!name || !content) return
  const input = document.getElementById(form.dataset.document)
  if (!input || input.disabled) {
    const error = form.closest("dialog").querySelector('[role="alert"]')
    if (error) error.textContent = "Tunggu unggahan sebelumnya selesai, lalu coba lagi."
    return
  }
  uploadBatch(input, [new File([content], name + ".txt", {type:"text/plain"})])
  form.closest("dialog").close()
  form.reset()
})
document.addEventListener("keydown", event => {
  if (event.key === "Escape") {
    for (const menu of document.querySelectorAll("details.menu[open]")) {
      menu.open = false
      menu.querySelector("summary").focus()
    }
  }
})

// Keep edits in the browser's native undo stack. Only insert text from the
// clipboard or drag sources. The server also sanitizes preview and saved HTML.
let selectionForLink
function formatInstructions(command, value) {
  const editor = document.getElementById("instructions")
  if (!editor) return
  editor.focus()
  document.execCommand(command, false, value)
  editor.dispatchEvent(new Event("input", {bubbles:true}))
}
document.addEventListener("paste", event => {
  if (!event.target.closest("#instructions")) return
  event.preventDefault()
  formatInstructions("insertText", event.clipboardData.getData("text/plain"))
})
document.addEventListener("drop", event => {
  if (event.target.closest("#instructions")) event.preventDefault()
})
document.addEventListener("mousedown", event => {
  if (event.target.closest("button[data-format]")) event.preventDefault()
})
document.addEventListener("click", event => {
  const target = event.target.closest("button[data-format]")
  if (!target) return
  const format = target.dataset.format
  if (format !== "createLink") {
    formatInstructions(format)
    return
  }
  const selection = getSelection()
  selectionForLink = selection.rangeCount && document.getElementById("instructions").contains(selection.anchorNode)
    ? selection.getRangeAt(0).cloneRange() : null
  const dialog = document.getElementById("inline-link")
  dialog.querySelector(".form-error").textContent = ""
  dialog.showModal()
})
document.addEventListener("change", event => {
  if (event.target.matches("select[data-format]")) formatInstructions(event.target.dataset.format, event.target.value)
})
document.addEventListener("submit", event => {
  if (!event.target.matches("[data-insert-link]")) return
  event.preventDefault()
  const dialog = event.target.closest("dialog")
  let url
  try { url = new URL(new FormData(event.target).get("url")) } catch {}
  if (!url || !["https:", "http:"].includes(url.protocol)) {
    dialog.querySelector(".form-error").textContent = "Gunakan tautan http atau https."
    return
  }
  dialog.close()
  document.getElementById("instructions").focus()
  const selection = getSelection()
  if (selectionForLink) {
    selection.removeAllRanges()
    selection.addRange(selectionForLink)
  }
  if (selection.isCollapsed) {
    const anchor = document.createElement("a")
    anchor.textContent = url.host
    anchor.href = url.href
    formatInstructions("insertHTML", anchor.outerHTML)
  } else formatInstructions("createLink", url.href)
  selectionForLink = null
  event.target.reset()
})
window.addEventListener("beforeunload", event => {
  if (document.querySelector('[data-pending="true"], input[data-upload][aria-busy=true]')) {
    event.preventDefault()
    event.returnValue = true
  }
})

// Sharing needs a direct user gesture. Keep the URL selectable on browsers
// without the Web Share or asynchronous clipboard APIs.
document.addEventListener("click", async event => {
  const button = event.target.closest("[data-share]")
  if (!button) return
  const field = document.getElementById(button.dataset.source || "join-url")
  const result = button.closest("dialog").querySelector(".copy-status, #share-result")
  if (button.dataset.share === "native") {
    try {
      await navigator.share({title: "Sea Learning", text: "Gabung kelas " + button.closest("dialog").querySelector("h3").textContent, url: field.value})
    } catch (err) {
      if (err.name !== "AbortError") result.textContent = "Pilih Salin tautan untuk membagikan kelas ini."
    }
    return
  }
  let copied = false
  try {
    await navigator.clipboard.writeText(field.value)
    copied = true
  } catch {
    field.focus()
    field.select()
    try { copied = document.execCommand("copy") } catch {}
  }
  result.textContent = copied ? "Tautan disalin." : "Salin tautan yang sudah dipilih."
})

// The progress line drives the classroom sequence. Suspend its clock while
// the diagram is out of view and resume from the same point on return.
customElements.define("sea-class-relay", class extends HTMLElement {
  connectedCallback() {
    let inView = false
    const refresh = () => this.toggleAttribute("data-visible", inView && !document.hidden)
    const observer = new IntersectionObserver(([entry]) => {
      inView = entry.intersectionRatio >= .25
      refresh()
    }, { threshold:.25 })
    observer.observe(this)
    document.addEventListener("visibilitychange", refresh)
    this.dispose = () => {
      observer.disconnect()
      document.removeEventListener("visibilitychange", refresh)
    }
  }
  disconnectedCallback() { this.dispose?.() }
})

// Load the product illustration as it comes into view. A full example
// remains readable if Canvas or the animation module is unavailable.
customElements.define("sea-class-flow", class extends HTMLElement {
  connectedCallback() {
    let requested = false
    const observer = new IntersectionObserver(async ([entry]) => {
      if (this.observer !== observer) return
      this.toggleAttribute("data-visible", entry.isIntersecting)
      if (!entry.isIntersecting || requested) return
      requested = true
      try {
        const { mount } = await import("./class-flow.js")
        if (this.observer === observer) this.dispose = mount(this)
      } catch { /* Static document remains available. */ }
    })
    this.observer = observer
    observer.observe(this)
  }
  disconnectedCallback() {
    this.observer?.disconnect()
    this.observer = null
    this.dispose?.()
    this.dispose = null
  }
})

// Keep the shader and GPU work off the initial page load. The CSS beam
// remains available when WebGL is disabled or motion has been reduced.
customElements.define("sea-laser-flow", class extends HTMLElement {
  connectedCallback() {
    const reduced = matchMedia("(prefers-reduced-motion: reduce)")
    const observer = new IntersectionObserver(([entry]) => {
      if (observer !== this.observer) return
      this.toggleAttribute("data-visible", entry.isIntersecting)
      update()
    })
    const update = async () => {
      if (reduced.matches || !this.hasAttribute("data-visible")) {
        this.effect?.stop()
        if (reduced.matches) this.removeAttribute("data-rendered")
        return
      }
      if (!this.effect && !this.attempted) {
        this.attempted = true
        try {
          const { mount } = await import("./cta-laser.js")
          if (observer !== this.observer) return
          this.effect = mount(this)
        } catch { /* Keep the CSS treatment if the optional renderer is unavailable. */ }
      }
      if (observer === this.observer && !reduced.matches && this.hasAttribute("data-visible")) {
        this.effect?.start()
      }
    }
    this.observer = observer
    this.events = new AbortController()
    reduced.addEventListener("change", update, { signal:this.events.signal })
    observer.observe(this)
  }
  disconnectedCallback() {
    this.observer?.disconnect()
    this.observer = null
    this.events?.abort()
    this.effect?.dispose()
    this.effect = null
    this.attempted = false
  }
})

// The same inspector, file list and roster stay mounted across width changes.
// Native popovers provide a top layer, Escape handling and outside dismissal.
if ("showPopover" in HTMLElement.prototype) {
  const compact = matchMedia("(max-width: 599px)")
  const current = () => document.querySelector(".compact-sheet:popover-open")
  const trigger = panel => document.querySelector('[data-panel-open="' + panel.id + '"]')
  document.addEventListener("click", event => {
    if (!compact.matches) return
    const opener = event.target.closest("[data-panel-open]")
    if (opener) {
      const panel = document.getElementById(opener.dataset.panelOpen)
      if (!panel) return
      panel.popover = "auto"
      panel.setAttribute("role", "dialog")
      panel.showPopover()
      panel.querySelector("[data-panel-close]")?.focus({ preventScroll: true })
      return
    }
    const panel = current()
    if (panel && event.target.closest("[data-panel-close], .pupil, .tree-file a")) {
      panel.hidePopover()
      trigger(panel)?.focus({ preventScroll: true })
    }
  })
  document.addEventListener("toggle", event => {
    const panel = event.target
    if (!panel.matches(".compact-sheet") || event.newState !== "closed" || panel.matches(":popover-open")) return
    panel.removeAttribute("popover")
    panel.setAttribute("role", "complementary")
    if (compact.matches && document.activeElement === document.body) trigger(panel)?.focus({ preventScroll: true })
  }, true)
  document.addEventListener("keydown", event => {
    const panel = current()
    if (!panel || event.key !== "Tab" || document.querySelector("dialog[open]")) return
    const items = [...panel.querySelectorAll("a[href],input,button,select,textarea,summary,[tabindex]")]
      .filter(el => el.tabIndex >= 0 && !el.matches(":disabled") && el.getClientRects().length)
    if (!items.length) return
    const edge = event.shiftKey ? items[0] : items.at(-1)
    if (document.activeElement === edge) {
      event.preventDefault()
      ;(event.shiftKey ? items.at(-1) : items[0]).focus()
    }
  })
  compact.addEventListener("change", () => current()?.hidePopover())
}
