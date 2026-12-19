import type { Locator, Page } from "@playwright/test"
import { button, edit, expect, open, post, register, test } from "./helpers"

async function center(item: Locator) {
  return item.evaluate(e => {
    const r = e.getBoundingClientRect()
    return { x:r.left + r.width/2, y:r.top + r.height/2 }
  })
}

async function drag(page: Page, source: Locator, target: Locator, kind: "agenda" | "class", cancel = false) {
  const from = await center(source)
  const to = await center(target)
  await page.mouse.move(from.x, from.y)
  await page.mouse.down()
  await page.mouse.move(from.x + 9, from.y + 2)
  await expect(page.locator("html")).toHaveAttribute("data-dragging", kind)
  const ghost = page.locator(kind === "agenda" ? "canvas[data-effect=drag]" : ".class-shadow")
  await expect(ghost).toBeVisible()
  await page.mouse.move(to.x, to.y, { steps: 12 })
  await expect(target).toHaveAttribute("data-drop", /before|after|date/)
  if (kind === "class") {
    const direction = Math.sign(to.y - from.y)
    await expect.poll(async () => (to.y - (await center(target)).y) * direction).toBeGreaterThan(35)
    await expect(page.locator(".class-order[data-moving]")).toHaveCount(1)
  }
  if (cancel) await page.keyboard.press("Escape")
  await page.mouse.up()
  await expect(ghost).toHaveCount(0)
  await expect(page.locator("[data-dragging],[data-drop],[data-moving]")).toHaveCount(0)
}

async function room(page: Page, name: string) {
  return (await post(page, "/api/aksi", { Create:{ name, section:"XI-A" } })).id
}

test("Urutan seret kelas hanya milik akun aktif, termasuk sesudah memuat ulang dan mengganti setelan", async ({ page }) => {
  await register(page, "Guru")
  for (const name of ["Biologi", "Kimia", "Fisika"]) await room(page, name)
  await open(page, "/dashboard")
  const links = page.locator(".sidebar .class-item")
  const list = page.locator(".class-order")
  await expect(links).toHaveCount(3)
  await drag(page, links.last(), links.first(), "class", true)
  await expect(links.first()).toContainText("Biologi")
  await drag(page, links.first(), links.last(), "class")
  await expect(list).toHaveAttribute("aria-busy", "false")
  await expect(page).toHaveURL("/dashboard")
  await expect(links).toHaveText([/Kimia/, /Fisika/, /Biologi/])
  await open(page, "/dashboard/kalender")
  await expect(links).toHaveText([/Kimia/, /Fisika/, /Biologi/])
  await links.last().focus()
  await page.keyboard.press("Alt+ArrowUp")
  await expect(list).toHaveAttribute("aria-busy", "false")
  await expect(links).toHaveText([/Kimia/, /Biologi/, /Fisika/])
  await post(page, "/api/akun", { Preferences:{ dark:true, zone:8 } })
  await open(page, "/dashboard")
  await expect(page.locator(".application")).toHaveClass(/dark/)
  await expect(links).toHaveText([/Kimia/, /Biologi/, /Fisika/])
  await links.nth(1).click()
  await expect(page).toHaveURL(/\/dashboard\/kelas\/\d+$/)
  await expect(links.nth(1)).toHaveAttribute("aria-current", "page")
  await drag(page, links.nth(1), links.first(), "class")
  await expect(links.first()).toHaveAttribute("aria-current", "page")
  await expect(links.first()).toContainText("Biologi")
  await expect(links.nth(1)).not.toHaveAttribute("aria-current")
})

test.describe("Menu di ponsel", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 820 } })

  test("Pegangan memindahkan kelas tanpa membuka tautan atau menutup menu", async ({ page, browserName }) => {
    await register(page, "Guru")
    for (const name of ["Seni", "Fisika", "Bahasa"]) await room(page, name)
    await open(page, "/dashboard")
    await page.locator(".hamburger").tap()
    const links = page.locator(".class-order .class-item")
    const grips = links.locator(".class-grab")
    await expect(grips.last()).toBeInViewport()
    await expect(grips.last()).toHaveCSS("touch-action", "none")
    await expect.poll(() => page.locator(".sidebar").evaluate(e =>
      e.getAnimations().every(a => a.playState !== "running"))).toBe(true)
    if (browserName === "chromium") {
      const cdp = await page.context().newCDPSession(page)
      const from = await center(grips.last())
      const to = await center(grips.first())
      await cdp.send("Input.dispatchTouchEvent", { type:"touchStart", touchPoints:[from] })
      for (let i = 1; i <= 10; i++) {
        const y = from.y + (to.y - from.y) * i / 10
        await cdp.send("Input.dispatchTouchEvent", { type:"touchMove", touchPoints:[{ x:from.x, y }] })
      }
      await expect(links.first()).toHaveAttribute("data-drop", "before")
      await expect.poll(async () => (await center(grips.first())).y - to.y).toBeGreaterThan(35)
      await cdp.send("Input.dispatchTouchEvent", { type:"touchEnd", touchPoints:[] })
      await cdp.detach()
    } else {
      await drag(page, grips.last(), links.first(), "class")
    }
    await expect(links).toHaveText([/Bahasa/, /Seni/, /Fisika/])
    await expect(page.locator(".class-order")).toHaveAttribute("aria-busy", "false")
    await expect(page).toHaveURL("/dashboard")
    await expect(page.locator(".sidebar")).toBeVisible()
    await links.first().tap()
    await expect(page.locator(".sidebar")).toBeHidden()
    await expect(page.locator(".class-banner")).toContainText("Bahasa")
  })
})

test("Pemilik mengurutkan agenda, pindah hari dan menghapus setelah konfirmasi", async ({ page }) => {
  await page.setViewportSize({width:1440,height:940})
  await register(page, "Guru")
  const now = new Date(Date.now() + 8 * 3600_000)
  const at = Date.UTC(now.getUTCFullYear(),now.getUTCMonth(),now.getUTCDate(),1)/1000
  const subjects = ["Biologi","Kimia","Matematika"]
  for (const [i,name] of subjects.entries()) {
    const id = await room(page,name)
    await edit(page, id, { Event:{ title:"Diskusi " + name, at: at + i*3600, teachers_only:false } })
  }
  await open(page, "/dashboard/kalender")
  await button(page,"Minggu").click()
  const host = page.locator(".today .event-stack")
  const destination = page.locator(".date-cell").nth(now.getUTCDay() === 0 ? 5 : now.getUTCDay())
  const cards = host.locator(".stack-card")
  const headings = host.locator(".sheet-heading strong")
  const show = async () => {
    await page.mouse.move(0,0)
    await expect(host.locator(".folder-grip")).toHaveAttribute("aria-expanded", "false")
    await host.hover()
    await expect(host.locator(".folder-grip")).toHaveAttribute("aria-expanded","true")
    await expect.poll(() => host.evaluate(e => Array.from(e.querySelectorAll(".stack-card"))
      .every(c => !c.getAnimations().some(a => a.playState === "running")))).toBe(true)
  }
  await expect(headings).toHaveText(subjects)
  await show()
  await drag(page,cards.first(),cards.last(),"agenda")
  await expect(headings).toHaveText(["Kimia","Matematika","Biologi"])
  await show()
  await drag(page,cards.nth(1),destination,"agenda")
  await expect(destination.locator(".agenda-sheet")).toContainText("Diskusi Matematika")
  await expect(destination.locator(".sheet-time")).toHaveText("11.00")
  await expect(headings).toHaveText(["Kimia","Biologi"])

  await button(page, "Agenda").click()
  const entry = page.locator(".agenda-entry").filter({ hasText:"Diskusi Matematika" })
  await entry.click()
  await button(page,"Hapus kegiatan").click()
  const confirm = page.locator("#confirm")
  await button(confirm,"Batal").click()
  await expect(entry).toBeVisible()
  await expect(page.locator(".paper-effect")).toHaveCount(0)
  await entry.click()
  await button(page,"Hapus kegiatan").click()
  await button(confirm,"Hapus").click()
  const paper = page.locator("canvas[data-effect=delete]")
  await expect(paper).toBeAttached()
  await expect(entry).toHaveCount(0)
  await expect(paper).toHaveCount(0)
  await open(page,"/dashboard/kalender")
  await expect(headings).toHaveText(["Kimia","Biologi"])
  await expect(page.locator(".calendar")).not.toContainText("Diskusi Matematika")
})

test("Papan ketik mengurutkan kartu dan memindahkan tanggal tanpa mengubah jam", async ({page}) => {
  await register(page, "Guru")
  const id = await room(page, "Ekonomi")
  const now = new Date(Date.now() + 8 * 3600_000)
  const at = Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), 12, 1) / 1000
  for (const [i, title] of ["Evaluasi", "Diskusi"].entries()) {
    await edit(page, id, { Event:{ title, at:at + i * 3600, teachers_only:false } })
  }
  await open(page, "/dashboard/kalender")
  const folder = page.locator(".event-stack")
  const sheet = page.locator(".agenda-sheet").filter({ hasText:"Diskusi" })
  await folder.locator(".folder-grip").focus()
  await page.keyboard.press("Tab")
  await page.keyboard.press("Tab")
  await expect(sheet).toBeFocused()
  await page.keyboard.press("Alt+ArrowUp")
  await expect(folder.locator(".sheet-title")).toHaveText(["Diskusi", "Evaluasi"])
  await expect(sheet).toBeFocused()
  await page.keyboard.press("Alt+ArrowRight")
  const tomorrow = page.locator('.date-cell[data-day$="-13"]')
  await expect(tomorrow.locator(".sheet-title")).toHaveText("Diskusi")
  await expect(tomorrow.locator(".sheet-time")).toHaveText("10.00")
  await expect(sheet).toBeFocused()
  await page.keyboard.press("Escape")
  await button(page, "Agenda").click()
  const second = page.locator(".agenda-entry").filter({hasText:"Diskusi"})
  await second.press("Alt+ArrowLeft")
  await expect(page.locator('.agenda-list [data-day$="-12"] .agenda-title')).toHaveText(["Evaluasi", "Diskusi"])
  await expect(second).toBeFocused()
})
