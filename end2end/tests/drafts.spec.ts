import { randomUUID } from "node:crypto"
import { button, createClass, demo, expect, open, post, register, test } from "./helpers"

function gate() {
  let release!: () => void
  const wait = new Promise<void>(resolve => { release = resolve })
  return { release, wait }
}

test("Navigasi menunggu nilai yang masih dikirim, termasuk perubahan setelah klik pertama", async ({ page }) => {
  await demo(page, "Guru")
  const path = "/dashboard/kelas/1/tugas/1/6"
  await open(page, path)
  const first = gate()
  const waiting = gate()
  const note = "Bacaan " + randomUUID()
  const feedback = page.locator("[name=feedback]")
  await page.route("**/api/aksi", async route => {
    if (route.request().postDataJSON()?.Class?.action?.Grade) {
      waiting.release()
      await first.wait
    }
    await route.continue()
  })
  try {
    await feedback.fill(note)
    await page.locator('.sidebar a[href="/dashboard/kalender"]').click()
    await Promise.race([waiting.wait, page.waitForURL("/dashboard/kalender")])
    await expect(page).toHaveURL(path)
    await expect(page.locator(".mark-panel")).toHaveAttribute("data-pending", "true")
    await feedback.fill(note + " lengkap")
  } finally {
    first.release()
  }
  await expect(page).toHaveURL("/dashboard/kalender")
  await open(page, path)
  await expect(feedback).toHaveValue(note + " lengkap")
})

test("Pembatalan navigasi mempertahankan isian dan unggahan yang sedang diproses", async ({ page }) => {
  await register(page, "Guru")
  const { id } = await createClass(page)
  const room = "/dashboard/kelas/" + id
  await open(page, room + "/setelan")
  const field = page.locator('.class-settings input[name="name"]')
  const home = page.locator('.sidebar a[href="/dashboard"]')
  const confirm = page.locator("#confirm")
  await field.fill("Perubahan belum disimpan")
  await home.click()
  await expect(confirm).toContainText("Perubahan belum tersimpan")
  await button(confirm, "Batal").click()
  await expect(field).toHaveValue("Perubahan belum disimpan")
  await home.click()
  await button(confirm, "Tinggalkan halaman").click()
  await expect(page).toHaveURL("/dashboard")
  await expect(page.locator(".class-card")).toContainText("Ekologi Laut")
  await open(page, room + "/materi")
  const upload = gate()
  await page.route("**/api/unggah/*", async route => {
    await upload.wait
    await route.continue()
  })
  try {
    await page.locator("#lesson-input").setInputFiles({
      name: "Laut.txt", mimeType: "text/plain", buffer: Buffer.from("Pelajaran di tepi pantai"),
    })
    await expect(page.locator("#lesson-input")).toHaveAttribute("aria-busy", "true")
    await home.click()
    await expect(confirm).toContainText("Unggahan belum selesai")
    await button(confirm, "Batal").click()
  } finally {
    upload.release()
  }
  await expect(page.locator(".paper")).toContainText("Pelajaran di tepi pantai")
})

test("Membaca notifikasi tidak menghapus perubahan setelan kelas yang belum disimpan", async ({ page, browser, baseURL }) => {
  await register(page, "Guru")
  const { id } = await createClass(page)
  const path = "/dashboard/kelas/" + id + "/setelan"
  await open(page, path)
  await page.locator(".share-class").click()
  const code = (await page.locator("#join-url").inputValue()).split("/").at(-1)!
  await button(page.locator("#share-class"), "Tutup").click()
  const field = page.locator('.class-settings input[name="name"]')
  await field.fill("Ekosistem terumbu karang")
  const student = await browser.newPage({ baseURL })
  try {
    await register(student, "Siswa")
    await post(student, "/api/aksi", { Join: { code } })
  } finally { await student.close() }
  await page.bringToFront()
  await page.evaluate(() => window.dispatchEvent(new Event("focus")))
  await expect(page.locator("summary[title=Notifikasi] .badge")).toHaveText("1")
  await page.getByTitle("Notifikasi", { exact: true }).click()
  await expect(page.locator(".notifications a")).toContainText("bergabung")
  await button(page, "Tandai dibaca").click()
  await expect(page.locator("summary[title=Notifikasi] .badge")).toHaveCount(0)
  await expect(field).toHaveValue("Ekosistem terumbu karang")
  await expect(page.locator(".class-settings form[data-pending]")).toHaveAttribute("data-pending", "true")
  await button(page.locator(".settings-save"), "Simpan").click()
  await expect(page.locator(".snack")).toContainText("Perubahan disimpan")
  await open(page, path)
  await expect(field).toHaveValue("Ekosistem terumbu karang")
  await expect(page.locator("summary[title=Notifikasi] .badge")).toHaveCount(0)
})
