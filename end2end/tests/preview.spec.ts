import { button, createClass, demo, expect, open, post, register, test } from "./helpers"
import type { Page } from "@playwright/test"

const studio = "/dashboard/kelas/1/materi"
const timeout = 45_000

async function rendered(page: Page, text: string | RegExp, number = 1) {
  const viewer = page.locator("sea-document")
  await expect(viewer.locator(".textLayer, [role=alert]")).toContainText(text, { timeout })
  await expect(viewer).toHaveAttribute("aria-busy", "false", { timeout })
  const sheet = viewer.locator('.pdf-page[data-page="' + number + '"]')
  await expect(sheet.locator("canvas")).toBeVisible()
  await expect(page.locator(".paper")).toHaveCount(0)
  const painted = await sheet.locator("canvas").evaluate((canvas: HTMLCanvasElement) => {
    const { width, height } = canvas
    const bitmap = canvas.getContext("2d")!.getImageData(0, 0, width, height)
    let ink = 0
    for (let i = 0; i < bitmap.data.length; i += 16)
      if (bitmap.data[i + 3] && bitmap.data[i] < 220) ink++
    return ink
  })
  expect(painted).toBeGreaterThan(30)
  return (await viewer.getAttribute("data-src"))!
}

test("PDF asli, Word dan PowerPoint menampilkan halaman lengkap, sorotan, zoom dan navigasi", async ({ page }) => {
  test.setTimeout(165_000)
  await demo(page, "Guru")
  await open(page, studio + "/1")
  const path = await rendered(page, "Pergerakan Nasional", 3)
  const source = (await page.locator(".reader a[download]").getAttribute("href"))!
  expect(await (await page.request.get(path)).body()).toEqual(await (await page.request.get(source)).body())
  const range = await page.request.get(path, { headers: { Range: "bytes=0-4" } })
  expect(range.status()).toBe(206)
  expect(await range.text()).toBe("%PDF-")
  await expect(page.locator(".quote-highlights i").first()).toBeVisible()
  await expect(page.locator(".page-note")).toContainText("Tekankan peran Budi Utomo")
  const mark = page.locator(".quote-highlights i").first()
  await mark.scrollIntoViewIfNeeded()
  const rect = (await mark.boundingBox())!
  await page.mouse.click(rect.x + rect.width / 2, rect.y + rect.height / 2)
  await expect(page.locator(".quote-bubble")).toContainText("Tekankan peran Budi Utomo")
  await expect(page.locator(".quote-bubble .profile-name")).toHaveAttribute("href", "/dashboard/profil/1")
  await expect(page.locator(".quote-bubble .profile-photo")).toHaveAttribute("href", "/dashboard/profil/1")
  await button(page, "Tutup komentar").click()
  await expect(page.locator(".quote-bubble")).toBeHidden()
  await expect(page.getByLabel("Nomor halaman")).toHaveValue("3")
  await expect(page.locator(".jump")).toContainText("12")
  await button(page, "Halaman berikutnya").click()
  await rendered(page, "Membaca sumber", 4)
  await button(page, "Halaman sebelumnya").click()
  await rendered(page, "Budi Utomo", 3)
  await page.getByLabel("Nomor halaman").fill("8")
  await page.getByLabel("Nomor halaman").press("Enter")
  await rendered(page, "Diskusi kelompok", 8)
  const width = await page.locator(".pdf-page").evaluate(e => e.clientWidth)
  await button(page, "Perbesar halaman").click()
  await expect.poll(() => page.locator(".pdf-page").evaluate(e => e.clientWidth)).toBeGreaterThan(width)
  await button(page, "125% · Sesuaikan lebar").click()
  await button(page, "Perbesar").click()
  await expect(page.locator(".reader")).toHaveClass(/zoom/)
  await button(page, "Tutup layar penuh").click()
  await page.locator(".tree-file a").filter({ hasText: "Slide Kebangkitan" }).click()
  const slides = await rendered(page, /Kebangkitan/)
  await expect(page.locator("sea-document")).toHaveAttribute("data-pages", "3")
  await button(page, "Perbesar").click()
  await page.setViewportSize({ width: 1440, height: 586 })
  const reader = page.locator("sea-document")
  await reader.press("ArrowRight")
  await rendered(page, /Diskusi/, 2)
  await expect.poll(() => page.locator(".canvas").evaluate(e => {
    const slide = e.querySelector(".pdf-page")!.getBoundingClientRect()
    const frame = e.getBoundingClientRect()
    return slide.width > 500 && slide.top >= frame.top && slide.bottom <= frame.bottom
  })).toBeTruthy()
  await reader.press("Home")
  await rendered(page, /Kebangkitan/)
  await reader.press("Escape")
  await expect(page.locator(".reader")).not.toHaveClass(/zoom/)
  await page.setViewportSize({ width: 1280, height: 800 })
  await page.locator(".tree-file a").filter({ hasText: "Catatan Bacaan" }).click()
  const word = await rendered(page, "Catatan Bacaan")
  for (const url of [slides, word]) {
    const reply = await page.request.get(url)
    expect(reply.headers()["content-type"]).toBe("application/pdf")
    expect((await reply.body()).subarray(0,5).toString()).toBe("%PDF-")
  }
  await page.setViewportSize({ width: 375, height: 812 })
  await expect.poll(() => page.locator(".pdf-page").evaluate(e => e.clientWidth)).toBeLessThan(375)
  await rendered(page, /gagasan/)
  await page.locator(".textLayer").evaluate(el => {
    const text = [...el.querySelectorAll("span")].find(s => s.textContent?.includes("gagasan"))!
    const range = document.createRange()
    range.selectNodeContents(text)
    const selection = document.getSelection()!
    selection.removeAllRanges()
    selection.addRange(range)
    text.dispatchEvent(new MouseEvent("mouseup", { bubbles: true }))
  })
  await button(page, "Komentari pilihan").click()
  await expect(page.locator("#annotate blockquote")).toContainText("gagasan")
  await button(page.locator("#annotate"), "Batal").click()
})

test("Komentar PDF tersimpan di kutipan kedua tanpa mengubah halaman dan zoom", async ({ page }) => {
  await demo(page, "Guru")
  await open(page, studio + "/1")
  const source = (await page.locator(".reader a[download]").getAttribute("href"))!
  const buffer = await (await page.request.get(source)).body()
  await register(page, "Guru")
  const { id } = await createClass(page)
  await open(page, "/dashboard/kelas/" + id + "/materi")
  await page.locator("#lesson-input").setInputFiles({ name: "Sumber.pdf", mimeType: "application/pdf", buffer })
  const jump = page.getByLabel("Nomor halaman")
  const showPage = async () => {
    await jump.fill("9")
    await jump.press("Enter")
    await rendered(page, "Latihan sumber", 9)
  }
  await showPage()
  await button(page, "Perbesar halaman").click()
  await expect(page.getByTitle("Sesuaikan lebar")).toHaveText("125%")
  const text = page.locator(".textLayer")
  const occurrence = (select: boolean) => text.evaluate((layer, select) => {
    const walker = document.createTreeWalker(layer, NodeFilter.SHOW_TEXT)
    const ranges: Range[] = []
    while (walker.nextNode()) {
      const str = walker.currentNode.textContent!
      for (const match of str.matchAll(/yang/g)) {
        const r = new Range()
        r.setStart(walker.currentNode, match.index)
        r.setEnd(walker.currentNode, match.index + match[0].length)
        ranges.push(r)
      }
    }
    const r = ranges[1]
    if (select) {
      const selection = document.getSelection()!
      selection.removeAllRanges()
      selection.addRange(r)
      layer.dispatchEvent(new MouseEvent("mouseup", { bubbles: true }))
    }
    return r.getBoundingClientRect().left - layer.getBoundingClientRect().left
  }, select)
  await occurrence(true)
  await button(page, "Komentari pilihan").click()
  const form = page.locator("#annotate")
  await expect(form.locator("blockquote")).toHaveText("yang")
  const message = "Bandingkan sudut pandang kedua sumber."
  await form.locator("textarea").fill(message)
  await page.route("**/api/aksi", route => route.fulfill({
    status: 503, json: { message: "Coba sesaat lagi.", value: "", id: 0 },
  }), { times: 1 })
  await button(form, "Tambahkan").click()
  await expect(form.getByRole("alert")).toHaveText("Coba sesaat lagi.")
  await expect(form.locator("textarea")).toHaveValue(message)
  await button(form, "Tambahkan").click()
  await expect(form).toBeHidden()
  await expect(page.locator(".page-note")).toContainText(message)
  await expect(jump).toHaveValue("9")
  await expect(page.getByTitle("Sesuaikan lebar")).toHaveText("125%")
  const checkAnchor = async () => {
    const expected = await occurrence(false)
    const actual = await page.locator(".quote-highlights i").first().evaluate(e => parseFloat((e as HTMLElement).style.left))
    expect(Math.abs(actual - expected)).toBeLessThan(2)
  }
  await checkAnchor()
  await open(page, new URL(page.url()).pathname)
  await showPage()
  await checkAnchor()
  await page.locator(".quote-highlights button").first().press("Enter")
  await expect(page.locator(".quote-bubble")).toContainText(message)
  await page.keyboard.press("Escape")
  await expect(page.locator(".quote-bubble")).toBeHidden()
  await page.locator(".quote-highlights button").first().press("Enter")
  await button(page.locator(".quote-bubble"), "Hapus komentar pada dokumen").click()
  await button(page.locator("#confirm"), "Hapus").click()
  await expect(page.locator(".page-note")).toHaveCount(0)
  await expect(page.locator(".quote-highlights button")).toHaveCount(0)
  await expect(jump).toHaveValue("9")
  await open(page, new URL(page.url()).pathname)
  await showPage()
  await expect(page.locator(".page-note")).toHaveCount(0)
})

test("Excel dapat dibaca tanpa unduh, cek akses tetap berlaku untuk cache dan permintaan sebagian", async ({ page, browser, baseURL }) => {
  test.setTimeout(135_000)
  await demo(page, "Guru")
  const exported = await page.request.get("/ekspor/1?format=xlsx")
  expect(exported.ok()).toBeTruthy()
  await register(page, "Guru")
  const { id } = await createClass(page)
  const room = "/dashboard/kelas/" + id
  await open(page, room)
  await page.locator(".share-class").click()
  const code = (await page.locator("#join-url").inputValue()).split("/").at(-1)!
  await button(page.locator("#share-class"), "Tutup").click()
  await open(page, room + "/materi")
  await page.locator("#lesson-input").setInputFiles({
    name: "Rekap kelas.xlsx",
    mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    buffer: await exported.body(),
  })
  const url = await rendered(page, /Citra/)
  await expect(page.locator(".sheet-tabs button")).toHaveCount(1)
  const file = (await page.locator(".reader a[download]").getAttribute("href"))!
  const student = await browser.newPage({ baseURL })
  try {
    expect((await student.request.get(url)).status()).toBe(401)
    await register(student, "Siswa")
    expect((await student.request.get(url + "?info=1")).ok()).toBeFalsy()
    await post(student, "/api/aksi", { Join: { code } })
    expect((await student.request.get(url)).status()).toBe(403)
    await page.getByRole("switch", { name: "Izinkan unduhan" }).uncheck()
    await expect(page.locator(".application")).toHaveAttribute("aria-busy", "false")
    await page.getByRole("switch", { name: "Terbitkan ke kelas" }).check()
    await expect(page.locator(".snack")).toContainText("Materi diterbitkan")
    await open(student, room + "/materi")
    expect(await rendered(student, /Citra/)).toBe(url)
    await expect(student.locator(".reader a[download]")).toHaveCount(0)
    expect((await student.request.get(file)).status()).toBe(403)
    expect((await student.request.get(file.split("?")[0])).status()).toBe(403)
    await post(student, "/api/aksi", { Class: { class: id, action: { Leave: { successor: null } } } })
    expect((await student.request.get(url, { headers: { Range: "bytes=0-4" } })).ok()).toBeFalsy()
    expect((await student.request.get(url + "?info=1")).ok()).toBeFalsy()
  } finally { await student.close() }
})

test("Ponsel menampilkan berkas, daftar, detail dan panel nilai tanpa kehilangan pilihan", async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 })
  await demo(page, "Guru")
  await open(page, studio + "/1")
  await rendered(page, "Pergerakan Nasional", 3)
  const tree = page.locator("#material-tree")
  const detail = page.locator("#lesson-details")
  await expect(tree).toBeHidden()
  await expect(detail).toBeHidden()
  await button(page, "Daftar materi").click()
  await expect(tree).toBeVisible()
  await expect(button(tree, "Tutup panel")).toBeFocused()
  await page.keyboard.press("Escape")
  await expect(tree).toBeHidden()
  await button(page, "Detail materi").click()
  await expect(detail).toBeVisible()
  await button(detail, "Aktivitas").click()
  await expect(detail).toContainText("Pembaca")
  await button(detail, "Detail").click()
  await detail.locator(".read-progress").click()
  await expect(page.locator("#readers")).toBeVisible()
  await button(page.locator("#readers"), "Tutup").click()
  await expect(detail).toBeVisible()
  await button(detail, "Tutup panel").click()
  await button(page, "Daftar materi").click()
  await tree.getByText("Naskah Proklamasi", { exact: true }).click()
  await expect(tree).toBeHidden()
  await rendered(page, /Naskah Proklamasi/)
  await open(page, "/dashboard/kelas/1/tugas/1/6")
  const panel = page.locator("#grade-panel")
  await expect(page.locator(".mark-roster")).toBeHidden()
  await expect(panel).toBeHidden()
  await button(page, "Panel nilai").click()
  await expect(panel).toBeVisible()
  await expect(panel.locator(".mark-score")).toContainText("84")
  await expect(panel.locator(".mark-name .profile-name")).toHaveAttribute("href", "/dashboard/profil/6")
  await expect.poll(() => panel.locator("#grade-feedback").evaluate(el =>
    el.clientWidth / el.closest(".field")!.clientWidth
  )).toBeGreaterThan(0.85)
  await button(panel, "Tutup panel").click()
  await button(page, "Citra Lestari").click()
  await expect(page.locator("#grade-roster")).toBeVisible()
  await page.locator("#grade-roster").getByRole("searchbox").fill("Fajar Nugroho")
  await page.locator(".pupil").filter({ hasText: "Fajar Nugroho" }).click()
  await expect(page.locator("#grade-roster")).toBeHidden()
  await expect(page.locator(".no-submission")).toContainText("Fajar Nugroho")
  await button(page, "Penyerahan").click()
  await expect(panel).toBeVisible()
  await page.setViewportSize({ width: 1440, height: 900 })
  await expect(panel).toBeVisible()
  await expect(panel).not.toHaveAttribute("popover")
  await expect(page.locator("#grade-roster")).toBeVisible()
  await expect(page.locator(".panel-triggers")).toBeHidden()
})

test("Excel mempertahankan lembar, grafik, tabel dan angka terformat saat diperbesar", async ({ page }) => {
  await register(page, "Guru")
  const { id } = await createClass(page)
  await open(page, "/dashboard/kelas/" + id + "/materi")
  await page.locator("#lesson-input").setInputFiles("fixtures/ekosistem.xlsx")
  await rendered(page, /mangrove/)
  await expect(page.locator(".textLayer")).toContainText(/85[,.]0\s*%/)
  await expect(page.locator(".textLayer")).toContainText("Pantai Utara")
  const tabs = page.locator(".sheet-tabs")
  await expect(tabs.locator("button")).toHaveText(["Pesisir & mangrove", "Terumbu karang"])
  const hasChart = () => page.locator(".pdf-page canvas").evaluate((canvas: HTMLCanvasElement) => {
    // The first chart has green bars and the second one has blue bars.
    const { width, height } = canvas
    const data = canvas.getContext("2d")!.getImageData(0, 0, width, height).data
    let green = 0, blue = 0
    for (let i = 0; i < data.length; i += 20) {
      const r = data[i], g = data[i+1], b = data[i+2]
      if (r < 50 && g > 110 && b < g) green++
      if (r < 70 && g > 98 && b > 155) blue++
    }
    return { green, blue }
  })
  expect((await hasChart()).green).toBeGreaterThan(50)
  await button(tabs, "Terumbu karang").click()
  await rendered(page, /terumbu karang/i, 2)
  await expect(button(tabs, "Terumbu karang")).toHaveAttribute("aria-pressed", "true")
  expect((await hasChart()).blue).toBeGreaterThan(50)
  await button(page, "Perbesar").click()
  await button(page, "Perbesar halaman").click()
  await expect(page.getByTitle("Sesuaikan lebar")).toHaveText("125%")
  await page.keyboard.press("Escape")
  await expect(page.locator(".reader")).not.toHaveClass(/zoom/)
  await button(tabs, "Pesisir & mangrove").click()
  await rendered(page, /mangrove/)
})

test("Dokumen rusak memberikan pesan dan pengguna bisa mencoba lagi", async ({ page }) => {
  await register(page, "Guru")
  const { id } = await createClass(page)
  await open(page, "/dashboard/kelas/" + id + "/materi")
  await page.locator("#lesson-input").setInputFiles({
    name: "Tidak lengkap.docx", mimeType: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    buffer: Buffer.from("PK\x03\x04terputus"),
  })
  const viewer = page.locator("sea-document")
  await expect(viewer.getByRole("alert")).toContainText("Dokumen tidak bisa dibuka")
  await button(viewer, "Coba lagi").click()
  await expect(viewer.getByRole("alert")).toContainText("Dokumen tidak bisa dibuka")
  await expect(viewer.locator("canvas")).toHaveCount(0)
})

test("Lampiran di Aliran dan Tugas dibuka di tempat tanpa meninggalkan halaman", async ({ page }) => {
  test.setTimeout(115_000)
  await demo(page, "Siswa")
  await open(page, "/dashboard/kelas/1")
  const dialog = page.locator("#attachment-preview")
  const pdf = page.locator(".post button.attachment").filter({ hasText: "Pergerakan Nasional.pdf" }).first()
  await pdf.click()
  await expect(dialog).toBeVisible()
  await rendered(page, "Pergerakan Nasional", 3)
  await expect(dialog.locator(".page-note")).toContainText("Tekankan peran Budi Utomo")
  await button(dialog, "Tutup pratinjau").click()
  await expect(dialog).toBeHidden()
  await expect(dialog.locator("sea-document")).toHaveCount(0)
  await expect(page).toHaveURL("/dashboard/kelas/1")
  await open(page, "/dashboard/tugas/1/1")
  await page.locator(".student-grid button.attachment").filter({ hasText: "Rubrik Penilaian Esai.docx" }).click()
  await rendered(page, /Rubrik Penilaian Esai/)
  await page.keyboard.press("Escape")
  await expect(dialog).toBeHidden()
  await expect(dialog.locator("canvas")).toHaveCount(0)
  await expect(page).toHaveURL("/dashboard/tugas/1/1")
})
