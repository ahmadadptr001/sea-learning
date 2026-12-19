import { createHmac } from "node:crypto"
import type { Page } from "@playwright/test"
import { button, expect, identity, login, logout, open, ready, register, test } from "./helpers"

test("Saran sandi dapat diganti, peran hanya dipilih saat daftar, sesi mengubah navigasi", async ({ page, context }) => {
  await open(page, "/")
  const publicNav = page.locator(".public-header")
  await expect(publicNav.getByText("Daftar", { exact: true })).toBeVisible()
  await expect(publicNav.getByText("Coba gratis")).toBeVisible()
  await open(page, "/daftar")
  const input = page.locator("#account-password")
  await expect(input).toHaveValue(/^(?=.*[a-z])(?=.*[A-Z])(?=.*\d)(?=.*[!@]).{20}$/)
  await expect(page.locator("#sign-up #username")).toHaveAttribute("autocomplete", "username")
  await expect(input).toHaveAttribute("autocomplete", "new-password")
  const first = await input.inputValue()
  await button(page, "Pakai sandi sendiri").click()
  await expect(input).toBeEmpty()
  await input.fill("Contoh-Sendiri-23")
  await button(page, "Gunakan sandi kuat").click()
  const password = await input.inputValue()
  expect(password).not.toBe(first)
  expect(password).toHaveLength(20)
  await expect(page.locator("[name=role]")).toHaveCount(2)
  const student = identity("Siswa")
  await page.locator("[name=name]").fill(student.name)
  await page.locator("[name=login]").fill(student.login)
  await page.locator(".roles label").last().click()
  await button(page, "Daftar").click()
  await expect(page.locator("#sign-up")).toHaveCount(0)
  await expect(page.locator(".login-box .recovery-code")).toHaveText(/^[a-f0-9]{24}$/)
  await button(page, "Lanjutkan").click()
  await expect(page).toHaveURL(/\/dashboard\/tugas$/)
  await ready(page)
  await expect(page.locator(".sidebar .class-item")).toHaveCount(0)
  await logout(page)
  await login(page, student.login, password)
  await expect(page).toHaveURL(/\/dashboard\/tugas$/)
  await ready(page)
  const cookie = (await context.cookies()).find(c => c.name === "lumina")!
  expect(cookie.httpOnly).toBe(true)
  expect(cookie.expires - Date.now() / 1000).toBeGreaterThan(29 * 86400)
  for (const path of ["/", "/bantuan", "/privasi"]) {
    await open(page, path)
    await expect(publicNav.getByText("Dashboard", { exact: true })).toBeVisible()
    await expect(publicNav.locator('a[href="/masuk"]')).toHaveCount(0)
    const stored = await page.evaluate(() => [document.cookie, JSON.stringify(localStorage), JSON.stringify(sessionStorage)])
    expect(stored.join("")).not.toContain(password)
    expect(stored.join("")).not.toContain(cookie.value)
  }
  await page.setViewportSize({ width: 360, height: 760 })
  await publicNav.getByText("Dashboard", { exact: true }).click()
  await expect(page).toHaveURL(/\/dashboard$/)
  await logout(page)
  await open(page, "/")
  await expect(publicNav.getByText("Dashboard")).toHaveCount(0)
  await expect(publicNav.getByText("Daftar", { exact: true })).toBeVisible()
  await login(page, student.login, password, false)
  await expect(page).toHaveURL(/\/dashboard\/tugas$/)
  await ready(page)
  expect((await context.cookies()).find(c => c.name === "lumina")?.expires).toBe(-1)
})

test("Sesi tetap berlaku setelah browser ditutup dan berakhir jika dicabut dari perangkat lain", async ({ page, playwright, browserName, baseURL }, info) => {
  const user = await register(page, "Guru")
  const profile = info.outputPath("profile")
  const launch = () => playwright[browserName].launchPersistentContext(profile, { baseURL, headless: true })
  const first = await launch()
  try {
    const tab = await first.newPage()
    await login(tab, user.login, user.password)
    await expect(tab).toHaveURL(/\/dashboard$/)
    await ready(tab)
  } finally {
    await first.close()
  }
  const second = await launch()
  try {
    const tab = await second.newPage()
    await open(tab, "/")
    await expect(tab.locator(".public-header .dashboard-link")).toBeVisible()
    await open(tab, "/dashboard/kalender")
    await expect(tab.locator(".calendar")).toBeVisible()
    await open(page, "/dashboard/pengaturan")
    await button(page.locator(".security"), "Kelola").click()
    await expect(page.locator("#devices .option-row")).toHaveCount(2)
    await button(page.locator("#devices"), "Keluar").click()
    await expect(page.locator("#devices")).not.toBeVisible()
    await tab.evaluate(() => window.dispatchEvent(new Event("focus")))
    await expect(tab).toHaveURL(/\/masuk\?lanjut=/)
    await open(tab, "/")
    await expect(tab.locator(".public-header .dashboard-link")).toHaveCount(0)
    await open(page, "/")
    await expect(page.locator(".public-header .dashboard-link")).toBeVisible()
  } finally {
    await second.close()
  }
})

async function beforeHydration(tab: Page, path: string) {
  let resume!: () => void
  const paused = new Promise<void>(resolve => { resume = resolve })
  await tab.route(/\.wasm(\?.*)?$/, async route => {
    await paused
    await route.continue()
  })
  await tab.goto(path, { waitUntil: "domcontentloaded" })
  return resume
}

test("Email dan sandi dari pengelola sandi bertahan sejak halaman pertama tampil", async ({ page, browser, baseURL }) => {
  const user = await register(page, "Guru")
  const tab = await browser.newPage({ baseURL })
  const resume = await beforeHydration(tab, "/masuk")
  try {
    const form = tab.locator('form#sign-in[method="post"][autocomplete="on"]')
    const username = form.locator('#username[autocomplete="username"]')
    const password = form.locator('input[type="password"][autocomplete="current-password"]')
    await expect(username).toBeVisible()
    await expect(password).toBeVisible()
    await expect(form.locator("[name=role],[name=otp]")).toHaveCount(0)
    // Simulate browser autofill before hydration, without input or keyboard events.
    await form.evaluate((el, account) => {
      el.querySelector<HTMLInputElement>("#username")!.value = account.login
      el.querySelector<HTMLInputElement>("#account-password")!.value = account.password
    }, { login: user.login, password: user.password })
    resume()
    await ready(tab)
    await expect(username).toHaveValue(user.login)
    await expect(password).toHaveValue(user.password)
    await button(form, "Masuk").click()
    await expect(tab).toHaveURL(/\/dashboard$/)
    await ready(tab)
  } finally {
    resume()
    await tab.close()
  }
})

test("Masuk saat aplikasi sedang dimuat hanya mengirim sekali dan bisa dibatalkan dengan mengedit isian", async ({ page, browser, baseURL }) => {
  const user = await register(page, "Siswa")
  const tab = await browser.newPage({ baseURL })
  const resume = await beforeHydration(tab, "/masuk")
  const posts: string[] = []
  tab.on("request", request => {
    if (request.method() === "POST") posts.push(new URL(request.url()).pathname)
  })
  try {
    const form = tab.locator("#sign-in")
    const password = form.locator("#account-password")
    await form.locator("#username").fill(user.login)
    await password.fill(user.password)
    await password.press("Enter")
    await expect(form.locator(".auth-wait")).toBeVisible()
    await form.locator("[name=remember]").uncheck()
    await expect(form.locator(".auth-wait")).toBeHidden()
    await password.press("Enter")
    await button(form, "Masuk").click()
    expect(posts).toEqual([])
    resume()
    await expect(tab).toHaveURL(/\/dashboard\/tugas$/)
    await ready(tab)
    expect(posts).toEqual(["/api/akun"])
    expect((await tab.context().cookies()).find(c => c.name === "lumina")?.expires).toBe(-1)
  } finally {
    resume()
    await tab.close()
  }
})

test("Peran yang dipilih sebelum aplikasi siap tetap berlaku saat daftar", async ({ page }) => {
  const user = identity("Siswa")
  const resume = await beforeHydration(page, "/daftar")
  try {
    const form = page.locator("#sign-up")
    await form.locator("[name=name]").fill(user.name)
    await form.locator("#username").fill(user.login)
    await form.locator("#account-password").fill(user.password)
    await form.locator(".roles label").last().click()
    await expect(form.locator("[name=role]:checked")).toHaveValue("Siswa")
    await button(form, "Daftar").click()
    await expect(form.locator(".auth-wait")).toBeVisible()
    resume()
    await expect(page.locator(".recovery-code")).toBeVisible()
    await button(page, "Lanjutkan").click()
    await expect(page).toHaveURL(/\/dashboard\/tugas$/)
    await ready(page)
  } finally {
    resume()
  }
})

// RFC 6238 code for a local test account enrolled in this test.
function otp(secret: string) {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
  const bits = Array.from(secret.replace(/=+$/, ""), c => alphabet.indexOf(c).toString(2).padStart(5, "0")).join("")
  const key = Buffer.from(bits.match(/.{8}/g)!.map(v => parseInt(v, 2)))
  const counter = Buffer.alloc(8)
  counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30000)))
  const digest = createHmac("sha1", key).update(counter).digest()
  const number = digest.readUInt32BE(digest.at(-1)! & 15) & 0x7fffffff
  return (number % 1_000_000).toString().padStart(6, "0")
}

test("Verifikasi dua langkah dan pemulihan akun pribadi", async ({ page }) => {
  const teacher = await register(page, "Guru")
  await open(page, "/dashboard/pengaturan")
  await button(page.locator(".security"), "Aktifkan").click()
  const mfa = page.locator("#mfa")
  await mfa.locator("[name=password]").fill(teacher.password)
  await button(mfa, "Siapkan aplikasi").click()
  await expect(mfa.locator(".recovery-code")).toBeVisible()
  const secret = await mfa.locator(".recovery-code").innerText()
  await mfa.locator("[name=otp]").fill(otp(secret))
  await button(mfa, "Konfirmasi kode").click()
  await expect(page.locator(".security")).toContainText("Aktif")
  await expect(mfa).not.toBeVisible()
  await logout(page)
  await login(page, teacher.login, teacher.password)
  await expect(page.locator("[name=otp]")).toBeVisible()
  await page.locator("[name=otp]").fill(otp(secret))
  await button(page, "Masuk").click()
  await expect(page).toHaveURL(/\/dashboard$/)
  await ready(page)
  await logout(page)
  await open(page, "/pemulihan")
  await page.locator("[name=login]").fill(teacher.login)
  await page.locator("[name=recovery]").fill(teacher.recovery)
  await page.locator("[name=password]").fill("Uji-pemulihan-2026!")
  await button(page, "Pulihkan").click()
  await expect(page.locator(".login-box .recovery-code")).toBeVisible()
  await expect(page.locator(".login-box .recovery-code")).not.toHaveText(teacher.recovery)
  await button(page, "Lanjutkan").click()
  await expect(page).toHaveURL(/\/dashboard$/)
  await ready(page)
})
