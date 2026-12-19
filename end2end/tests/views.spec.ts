import AxeBuilder from "@axe-core/playwright"
import { demo, expect, open, test, type Role } from "./helpers"

const views: Array<[Role | null, string[]]> = [
  [null, ["/", "/masuk", "/daftar", "/bantuan", "/bantuan/guru", "/pemulihan"]],
  ["Guru", [
    "/dashboard", "/dashboard/perlu-dinilai", "/dashboard/kelas/1", "/dashboard/kelas/1/materi",
    "/dashboard/kelas/1/tugas", "/dashboard/kelas/1/tugas/buat", "/dashboard/kelas/1/tugas/1/ubah",
    "/dashboard/kelas/1/tugas/1", "/dashboard/kelas/1/orang", "/dashboard/kelas/1/nilai",
    "/dashboard/kalender", "/dashboard/kelas/1/setelan", "/dashboard/pengaturan", "/dashboard/arsip", "/dashboard/profil/6",
  ]],
  ["Siswa", [
    "/", "/dashboard/kalender", "/dashboard", "/dashboard/tugas", "/dashboard/tugas/1/1",
    "/dashboard/kelas/1/materi", "/dashboard/nilai", "/dashboard/nilai/1", "/dashboard/profil/1",
  ]],
]

for (const [role, paths] of views) {
  test((role || "Publik") + " dapat membaca halaman di layar 320 sampai 1440 piksel", async ({ page, browserName }) => {
    test.setTimeout(300_000)
    if (role) await demo(page, role)
    for (const path of paths) {
      await test.step(path, async () => {
        await page.setViewportSize({ width: 1440, height: 900 })
        await open(page, path)
        await expect(page).toHaveURL(path)
        await expect(page.locator("html")).toHaveAttribute("lang", "id")
        await page.evaluate(() => document.fonts.ready)
        if (await page.locator("sea-document").count())
          await expect(page.locator("sea-document canvas")).toBeVisible({ timeout: 50_000 })
        const widths = browserName === "chromium"
          ? [1440, 1280, 1080, 1024, 920, 768, 680, 600, 599, 460, 390, 360, 320]
          : [1440, 1024, 768, 599, 390, 320]
        for (const width of widths) {
          await page.setViewportSize({ width, height: 860 })
          const overflow = await page.evaluate(async () => {
            await new Promise(requestAnimationFrame)
            if (document.documentElement.scrollWidth <= innerWidth + 1) return []
            return [
              document.documentElement.scrollWidth,
              ...[...document.querySelectorAll("body *")]
                .filter(el => {
                  const box = el.getBoundingClientRect()
                  return box.width > 0 && box.right > innerWidth + 1 &&
                    !el.closest(".grade-scroll,.calendar-scroll,[hidden],dialog:not([open]),details:not([open])>.popup")
                })
                .slice(0, 5)
                .map(el => el.nodeName + "." + String(el.className).slice(0, 64)),
            ]
          })
          expect.soft(overflow, path + " pada " + width + " px").toEqual([])
          if (browserName !== "chromium" || ![1440, 390].includes(width)) continue
          const report = await new AxeBuilder({ page })
            .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "best-practice"])
            .analyze()
          const issues = report.violations.map(v => ({
            rule: v.id,
            nodes: v.nodes.slice(0, 3).map(n => [n.target, n.failureSummary]),
          }))
          expect.soft(issues, path + " pada " + width + " px").toEqual([])
        }
      })
    }
  })
}
