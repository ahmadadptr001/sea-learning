import { expect, test as base, type Page, type Locator } from "@playwright/test"
import { randomUUID } from "node:crypto"

export { expect }
export type Role = "Guru" | "Siswa"

export const test = base.extend<{ watchErrors: void }>({
  watchErrors: [async ({ context }, use) => {
    const errors: string[] = []
    context.on("page", page => page.on("pageerror", error => {
      errors.push([new URL(page.url()).pathname, error.name, error.message, error.stack?.split("\n")[0]].join(" "))
    }))
    await use()
    expect(errors).toEqual([])
  }, { auto: true }],
})

export const button = (parent: Page | Locator, name: string) =>
  parent.getByRole("button", { name, exact: true })

export async function ready(page: Page) {
  await page.locator("html[data-hydrated]").waitFor({ state: "attached" })
}

export async function open(page: Page, path: string) {
  await page.goto(path)
  await ready(page)
}

export async function post(page: Page, route: string, data: unknown) {
  const response = await page.request.post(route, { data, headers: { "x-lumina": "1" } })
  expect(response.ok(), await response.text()).toBeTruthy()
  return response.json() as Promise<{ id: number, value: string, message: string }>
}

export async function demo(page: Page, role: Role) {
  await post(page, "/api/akun", { Demo: { role } })
}

export function identity(role: Role) {
  return {
    name: role === "Guru" ? "Guru Laut" : "Rina Pertiwi",
    role,
    login: randomUUID() + "@example.org",
    password: "Uji." + randomUUID() + "!9",
  }
}

export async function register(page: Page, role: Role) {
  const user = identity(role)
  const { value } = await post(page, "/api/akun", { Register: user })
  return { ...user, recovery: value }
}

export async function login(page: Page, login: string, password: string, remember = true) {
  await open(page, "/masuk")
  await expect(page.locator("[name=role]")).toHaveCount(0)
  await page.locator("input[name=login]").fill(login)
  await expect(page.locator("#account-password")).toBeVisible()
  await expect(page.locator("[name=remember]")).toBeChecked()
  if (!remember) await page.locator("[name=remember]").uncheck()
  await page.locator("#account-password").fill(password)
  await button(page, "Masuk").click()
}

export async function logout(page: Page) {
  await page.locator("summary.account").click()
  await button(page.locator(".account-panel"), "Keluar").click()
  await expect(page).toHaveURL(/\/$/)
  await ready(page)
}

export function edit(page: Page, id: number, action: unknown) {
  return post(page, "/api/aksi", { Class: { class: id, action } })
}

export function createClass(page: Page) {
  return post(page, "/api/aksi", { Create: { name: "Ekologi Laut", section: "X-A" } })
}
