import type { Page } from "@playwright/test"
import { readFile } from "node:fs/promises"
import { button, createClass, edit, expect, open, post, register, test } from "./helpers"

async function classroom(teacher: Page, student: Page) {
  const owner = await register(teacher, "Guru")
  const { id } = await createClass(teacher)
  const room = "/dashboard/kelas/" + id
  await open(teacher, room)
  await teacher.locator(".share-class").click()
  const code = (await teacher.locator("#join-url").inputValue()).split("/").at(-1)!
  await button(teacher.locator("#share-class"), "Tutup").click()
  const learner = await register(student, "Siswa")
  await post(student, "/api/aksi", { Join: { code } })
  const { id: task } = await edit(teacher, id, {
    SaveTask: { task: { title: "Proyek pemrograman", points: 100 }, mode: "Publish" },
  })
  return { id, task, room, owner, learner, grading: room + "/tugas/" + task, assignment: "/dashboard/tugas/" + id + "/" + task }
}

const file = (name: string, data: Buffer | string) =>
  ({ name, mimeType: "application/octet-stream", buffer: typeof data === "string" ? Buffer.from(data) : data })

test("Jawaban ZIP, Python, Rust dan format lain dipindai sebelum terlampir dan dapat dibaca guru", async ({ page, browser, baseURL }) => {
  test.setTimeout(180_000)
  const student = await browser.newPage({ baseURL })
  try {
    const { id, task, assignment, grading } = await classroom(page, student)
    await open(student, assignment)
    const input = student.locator("#submission-input")
    expect(await input.getAttribute("accept")).toBeNull()
    const card = student.locator(".submit-card")
    const endpoint = "/api/jawaban/" + id + "/" + task
    const upload = (sender: Page, name: string, buffer: Buffer) => sender.request.post(endpoint, {
      headers: { "x-lumina": "1" }, multipart: { file: file(name, buffer) },
    })
    const limit = 10 * 1024 * 1024
    const python = "def kelas():\n    return '<strong>laut</strong>'"
    const rust = 'fn main() { println!("Laut"); }'
    const data = Buffer.from([0, 12, 65, 88, 34, 78])
    const zip = await readFile("fixtures/jawaban.zip")
    expect((await upload(page, "latihan.zip", zip)).status()).toBe(403)
    const tooBig = await upload(student, "besar.rs", Buffer.alloc(limit + 1))
    expect(tooBig.ok()).toBe(false)
    expect(await tooBig.text()).toContain("10 MB")
    const corrupt = await upload(student, "rusak.zip", Buffer.from("arsip rusak"))
    expect(corrupt.ok()).toBe(false)
    expect(await corrupt.text()).toContain("ZIP")
    const exact = await upload(student, "ukur.dat", Buffer.alloc(limit, 81))
    expect(exact.ok(), await exact.text()).toBeTruthy()
    expect((await exact.json()).size).toBe(limit)
    await input.setInputFiles([file("latihan.zip", zip), file("laut.py", python), file("main.rs", rust),
      file("biner.custom", data), file("kebesaran.dat", Buffer.alloc(limit + 1))])
    await expect(student.locator("#uploads")).toContainText("maksimal 10 MB")
    await expect(card.locator(".file-entry")).toHaveCount(4, { timeout: 90_000 })
    await expect(card).not.toContainText("kebesaran.dat")
    await expect(card).toHaveAttribute("data-pending", "false")
    await open(student, assignment)
    const preview = student.locator("#attachment-preview")
    for (const [filename, text] of [["laut.py", python], ["main.rs", rust]]) {
      await card.locator("button.attachment").filter({ hasText: filename }).click()
      await expect(preview.locator("code")).toHaveText(text)
      await expect(preview.locator("code strong")).toHaveCount(0)
      await button(preview, "Tutup pratinjau").click()
    }
    await card.locator("button.attachment").filter({ hasText: "latihan.zip" }).click()
    await expect(preview.locator(".archive-list")).toContainText("src/main.rs")
    await expect(preview.locator(".archive-list")).toContainText("latihan.py")
    await button(preview, "Tutup pratinjau").click()
    await card.locator("button.attachment").filter({ hasText: "biner.custom" }).click()
    const url = (await preview.locator(".file-summary a[download]").getAttribute("href"))!.split("?")[0]
    const response = await student.request.get(url)
    expect(response.headers()["content-disposition"]).toContain("attachment")
    expect(response.headers()["content-type"]).toBe("application/octet-stream")
    expect(response.headers()["content-security-policy"]).toContain("sandbox")
    expect(await response.body()).toEqual(data)
    expect((await page.request.get(url)).status()).toBe(403)
    await button(preview, "Tutup pratinjau").click()
    await button(card, "Serahkan").click()
    await button(student.locator("#confirm"), "Serahkan").click()
    await expect(button(student, "Batalkan penyerahan")).toBeVisible()
    await open(page, grading)
    await expect(page.locator(".archive-list")).toContainText("latihan.py")
    await button(page.locator(".file-picker"), "main.rs").click()
    await expect(page.locator(".code-paper code")).toHaveText(rust)
    expect(await (await page.request.get(url)).body()).toEqual(data)
  } finally {
    await student.close()
  }
})

test("Foto dan nama membuka profil anggota bersama, komentar kelas dan pribadi bisa dihapus sesuai izin", async ({ page, browser, baseURL }) => {
  test.setTimeout(150_000)
  const student = await browser.newPage({ baseURL })
  const guest = await browser.newPage({ baseURL })
  try {
    const { id, room, owner, learner, assignment, grading } = await classroom(page, student)
    await edit(page, id, { Post: { id: 0, body: "Selamat mengerjakan", files: [] } })
    await open(student, room)
    const postBox = student.locator(".post").filter({ hasText: "Selamat mengerjakan" })
    const ownerProfile = (await postBox.locator(".profile-name").getAttribute("href"))!
    await postBox.locator(".profile-photo").click()
    await expect(student).toHaveURL(ownerProfile)
    await expect(student.locator(".member-profile h1")).toHaveText(owner.name)
    await expect(student.locator(".member-profile")).not.toContainText(owner.login)
    await expect(student.locator(".profile-course")).toHaveCount(1)
    await student.locator(".profile-course a").first().click()
    await expect(student).toHaveURL(room)
    await postBox.locator("input[name=body]").fill("Terima kasih")
    await postBox.locator("input[name=body]").press("Enter")
    await expect(postBox.locator(".comment-item")).toContainText("Terima kasih")
    await expect(postBox.locator("input[name=body]")).toHaveValue("")
    await open(page, room)
    const comment = page.locator(".comment-item").filter({ hasText: "Terima kasih" })
    const path = (await comment.locator(".profile-name").getAttribute("href"))!
    expect(await comment.locator(".profile-photo").getAttribute("href")).toBe(path)
    await comment.locator(".profile-name").click()
    await expect(page).toHaveURL(path)
    await expect(page.locator(".member-profile h1")).toHaveText(learner.name)
    await expect(page.locator(".profile-course .btn")).toHaveText("Lihat nilai")
    await page.locator(".profile-course .btn").click()
    await expect(page).toHaveURL(room + "/nilai/" + path.split("/").at(-1))
    await open(page, room + "/orang")
    await page.locator(".person-row").filter({ hasText: learner.name }).locator(".profile-photo").click()
    await expect(page).toHaveURL(path)
    await register(guest, "Siswa")
    await open(guest, path)
    await expect(guest.locator(".workspace")).toContainText("Profil tidak tersedia")
    await expect(guest.locator(".workspace")).not.toContainText(learner.login)
    await open(page, room)
    const confirm = page.locator("#confirm")
    await button(comment, "Hapus komentar kelas").click()
    await button(confirm, "Batal").click()
    await expect(comment).toBeVisible()
    await expect(page.locator("canvas[data-effect=delete]")).toHaveCount(0)
    await button(comment, "Hapus komentar kelas").click()
    await button(confirm, "Hapus").click()
    await expect(page.locator("canvas[data-effect=delete]")).toBeAttached()
    await expect(comment).toHaveCount(0)
    await open(student, room)
    await expect(postBox.locator(".comment-item")).toHaveCount(0)
    await open(student, assignment)
    const publicThread = student.locator(".class-thread")
    await publicThread.locator("input").fill("Boleh pakai Rust?")
    await publicThread.locator("input").press("Enter")
    await expect(publicThread.locator(".comment-item")).toContainText("Boleh pakai Rust?")
    await button(student, "Tambahkan komentar untuk Guru Laut").click()
    const privateCard = student.locator(".private-card")
    await privateCard.locator("input").fill("Mohon periksa kiriman saya")
    await privateCard.locator("input").press("Enter")
    await expect(privateCard.locator(".comment-item")).toContainText("Mohon periksa kiriman saya")
    await open(page, grading)
    const chat = page.locator(".private-thread")
    await expect(chat.locator("summary")).toContainText("(1)")
    await expect(chat.locator(".delete-comment")).toHaveCount(0)
    await chat.locator("input").fill("Sudah saya baca")
    await chat.locator("input").press("Enter")
    await expect(chat.locator("summary")).toContainText("(2)")
    await open(student, assignment)
    await expect(privateCard.locator(".comment-item")).toHaveCount(2)
    await expect(privateCard.locator(".delete-comment")).toHaveCount(1)
    await publicThread.locator("input").fill("Pertanyaan yang belum dikirim")
    await button(privateCard, "Hapus komentar pribadi").click()
    await button(student.locator("#confirm"), "Hapus").click()
    await expect(student.locator("canvas[data-effect=delete]")).toBeAttached()
    await expect(privateCard.locator(".comment-item")).toHaveCount(1)
    await expect(privateCard.locator(".comment-item")).toHaveText(/Sudah saya baca/)
    await expect(publicThread.locator("input")).toHaveValue("Pertanyaan yang belum dikirim")
    await button(publicThread, "Hapus komentar kelas").click()
    await button(student.locator("#confirm"), "Hapus").click()
    await expect(publicThread.locator(".comment-item")).toHaveCount(0)
    await privateCard.locator(".profile-photo").click()
    await expect(student).toHaveURL(ownerProfile)
    // A focus refresh must reconcile the deletion without remounting the editor.
    await chat.locator("input").fill("Balasan yang belum dikirim")
    await page.bringToFront()
    await page.evaluate(() => window.dispatchEvent(new Event("focus")))
    await expect(chat.locator("summary")).toContainText("(1)")
    await expect(chat.locator("input")).toHaveValue("Balasan yang belum dikirim")
    await button(chat, "Hapus komentar pribadi").click()
    await button(confirm, "Hapus").click()
    await expect(chat.locator("summary")).toContainText("(0)")
    await open(student, assignment)
    await expect(privateCard.locator(".comment-item")).toHaveCount(0)
  } finally {
    await student.close()
    await guest.close()
  }
})

test("Kegagalan sementara satu berkas tetap menyimpan lampiran lain dan hanya mengulang yang gagal", async ({ page, browser, baseURL }) => {
  const student = await browser.newPage({ baseURL })
  try {
    const { assignment } = await classroom(page, student)
    await open(student, assignment)
    await student.route("**/api/jawaban/**", async route => {
      await route.fulfill({ status: 503, json: { message: "Pemindaian perlu diulang" } })
    }, { times: 1 })
    const input = student.locator("#submission-input")
    const card = student.locator(".submit-card")
    const rows = card.locator(".file-entry")
    await input.setInputFiles([file("fungsi.py", "print(1)"), file("fungsi.rs", "fn main() {}")])
    await expect(student.locator("#uploads")).toContainText("Pemindaian perlu diulang")
    await expect(rows).toHaveCount(1)
    await expect(input).toBeEnabled()
    await expect(card).toHaveAttribute("data-pending", "false")
    await button(student.locator("#uploads"), "Coba lagi").click()
    await expect(rows).toHaveCount(2)
    await expect(card).toHaveAttribute("data-pending", "false")
    await open(student, assignment)
    await expect(rows).toHaveCount(2)
    await expect(rows.filter({ hasText: "fungsi.py" })).toHaveCount(1)
    await expect(rows.filter({ hasText: "fungsi.rs" })).toHaveCount(1)
  } finally {
    await student.close()
  }
})


