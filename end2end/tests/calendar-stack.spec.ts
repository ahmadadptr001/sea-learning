import { type Locator } from "@playwright/test"
import { button, createClass, edit, expect, open, post, register, test } from "./helpers"

// A fan has real, overlapping click targets above the pocket. A vertical
// list, a single enlarged card, or clipped side cards must fail this check.
async function expectFan(folder: Locator, count: number) {
  await expect(folder.locator(".folder-grip")).toHaveAttribute("aria-expanded", "true")
  await expect.poll(() => folder.evaluate((host, n) => {
    const pocket = host.querySelector(".folder-pocket")!.getBoundingClientRect()
    const sleeves = Array.from(host.querySelectorAll(".stack-card:not([hidden])"))
    if (sleeves.length !== n || sleeves.some(e => e.getAnimations().some(a => a.playState === "running"))) return false
    const cards = sleeves.map(e => e.querySelector(".agenda-sheet")!)
    const rects = cards.map(e => e.getBoundingClientRect())
    const angles = sleeves.map(e => new DOMMatrixReadOnly(getComputedStyle(e).transform).b)
    if (n > 1 && (angles[0] >= 0 || angles[n - 1] <= 0)) return false
    return rects.every((r, i) => {
      const before = rects[i - 1]
      const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)
      return r.width >= 100 && r.height >= 100 && r.top >= 0 && r.left >= 0 &&
        r.right <= innerWidth + 1 && r.bottom <= innerHeight + 1 &&
        r.top + r.height / 2 < pocket.top && cards[i].contains(hit) &&
        (!before || (before.left < r.left && before.right > r.left && before.bottom > r.top))
    })
  }, count)).toBe(true)
}

test("Semua agenda akhir bulan bisa dibuka lewat sentuhan, kursor, dan keyboard", async ({ page, browser, baseURL }) => {
  await register(page, "Guru")
  const { id } = await createClass(page)
  await open(page, "/dashboard/kelas/" + id)
  await page.locator(".share-class").click()
  const code = (await page.locator("#join-url").inputValue()).split("/").at(-1)!
  const titles = [
    "Rapat persiapan lomba karya tulis bersama seluruh pengurus OSIS",
    "Penyerahan naskah terakhir untuk tugas kelompok",
    "Pementasan drama kelas di aula utama",
  ]
  // At noon in Makassar on the final day of the current month.
  const local = new Date(Date.now() + 8 * 3600_000)
  const at = Date.UTC(local.getUTCFullYear(), local.getUTCMonth() + 1, 0, 4) / 1000
  for (const title of titles) {
    await edit(page, id, { Event: { title, at, teachers_only: false } })
  }

  const student = await browser.newPage({ baseURL, hasTouch: true, viewport: { width: 360, height: 820 } })
  try {
    await register(student, "Siswa")
    await post(student, "/api/aksi", { Join: { code } })
    await open(student, "/dashboard/kalender")
    await button(student, "Bulan").click()
    const group = student.locator(".date-cell:not(.other) .event-stack")
    const entries = group.locator(".calendar-event")
    await expect(entries).toHaveCount(3)
    await expect(student.locator(".movable,.move-agenda,.agenda-grab")).toHaveCount(0)
    await expect(entries.nth(1)).toBeHidden()
    const dialog = student.locator("#appointment")
    for (const title of [...titles].reverse()) {
      await group.tap()
      await expectFan(group, 3)
      await entries.filter({ hasText: title }).tap()
      await expect(dialog).toBeVisible()
      await expect(dialog).toContainText(title)
      await expect(dialog).toContainText("Ekologi Laut · X-A")
      await expect(dialog.locator(".profile-name")).toHaveText("Guru Laut")
      await button(dialog, "Tutup").tap()
    }

    const desktop = await browser.newPage({
      baseURL, viewport: { width: 1440, height: 820 }, storageState: await student.context().storageState(),
    })
    try {
      await open(desktop, "/dashboard/kalender")
      const cards = desktop.locator(".date-cell:not(.other) .event-stack")
      const events = cards.locator(".calendar-event")
      await cards.hover()
      await expectFan(cards, 3)
      await events.first().click()
      await expect(desktop.locator("#appointment")).toBeVisible()
      await desktop.keyboard.press("Escape")
      await desktop.mouse.move(0, 0)
      await desktop.locator(".calendar-scroll").focus()
      await desktop.keyboard.press("Tab")
      await expect(cards.locator(".folder-grip")).toBeFocused()
      await expectFan(cards, 3)
      await desktop.keyboard.press("Tab")
      await expect(events.first()).toBeFocused()
      await desktop.keyboard.press("Tab")
      await expect(events.nth(1)).toBeFocused()
      await desktop.keyboard.press("Enter")
      await expect(desktop.locator("#appointment")).toBeVisible()
      await expect(desktop.locator("#appointment")).toContainText(titles[1])
      await desktop.keyboard.press("Escape")
      await expect(desktop.locator("#appointment")).toBeHidden()
    } finally {
      await desktop.close()
    }
  } finally {
    await student.close()
  }
})

test("Kartu tunggal dan kipas agenda tetap terangkat pada Bulan dan Minggu", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 960 })
  await register(page, "Guru")
  const { id } = await createClass(page)
  const local = new Date(Date.now() + 8 * 3600_000)
  const today = Date.UTC(local.getUTCFullYear(), local.getUTCMonth(), local.getUTCDate(), 4) / 1000
  const adjacent = today + (local.getUTCDay() === 1 ? 86400 : -86400)
  await edit(page, id, { Event: { title: "Pendalaman ekosistem", at: adjacent, teachers_only: false } })
  for (let i = 1; i <= 8; i++) {
    await edit(page, id, { Event: { title: "Studi ekologi " + i, at: today + i * 60, teachers_only: false } })
  }
  await open(page, "/dashboard/kalender")
  const solo = page.locator(".event-stack.solo")
  const group = page.locator(".today .event-stack")
  const dialog = page.locator("#appointment")
  for (const view of ["Bulan", "Minggu"]) {
    await button(page, view).click()
    await expect(solo).toHaveCount(1)
    await solo.hover()
    await expectFan(solo, 1)
    await page.mouse.move(0, 0)
    await expect(solo.locator(".folder-grip")).toHaveAttribute("aria-expanded", "false")
    await group.hover()
    await expectFan(group, 5)
    await button(group, "Agenda berikutnya").click()
    await expectFan(group, 3)
    await group.locator(".agenda-sheet").filter({ hasText: "Studi ekologi 7" }).click()
    await expect(dialog).toBeVisible()
    await expect(dialog).toContainText("Studi ekologi 7")
    await page.keyboard.press("Escape")
    await expect(dialog).toBeHidden()
  }
  await page.emulateMedia({ reducedMotion: "reduce" })
  await page.setViewportSize({ width: 320, height: 680 })
  await group.hover()
  await expectFan(group, 3)
  expect(await group.evaluate(e => e.getAnimations({ subtree: true }).length)).toBe(0)
  await button(group, "Agenda berikutnya").click()
  await button(group, "Agenda berikutnya").click()
  await expectFan(group, 2)
  await button(group, "Agenda sebelumnya").click()
  await expectFan(group, 3)
  await page.keyboard.press("Escape")
  await expect(group.locator(".folder-grip")).toHaveAttribute("aria-expanded", "false")
  await expect(group.locator(".stack-card:visible")).toHaveCount(1)
})

