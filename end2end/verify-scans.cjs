// Standalone integration check using only a new disposable test database.
// No SMTP, no demo accounts and no changes to the running application.
const { DatabaseSync } = require("node:sqlite")
const { once } = require("node:events")
const { createServer } = require("node:net")
const { randomUUID } = require("node:crypto")
const { readdirSync } = require("node:fs")
const { snapshot, start } = require("./test-server.cjs")
const assert = require("node:assert/strict")
const { resolve } = require("node:path")

const build = snapshot()
const { data } = build

async function runServer(unavailable, check) {
  const listener = createServer()
  listener.listen(0, "127.0.0.1")
  await once(listener, "listening")
  const address = "127.0.0.1:" + listener.address().port
  const base = "http://" + address
  await new Promise(resolve => listener.close(resolve))
  const stop = await start(build, base, { unavailable })
  try {
    const db = new DatabaseSync(resolve(data, "lumina.sqlite3"))
    try {
      await check(db, async (route, body, cookie, status = 200) => {
        const headers = { "x-lumina": "1" }
        if (cookie) headers.cookie = cookie
        if (!(body instanceof FormData)) {
          headers["content-type"] = "application/json"
          body = JSON.stringify(body)
        }
        const response = await fetch(base + route, { method: "POST", headers, body })
        const result = await response.json()
        assert.equal(response.status, status, result.message)
        return { ...result, cookie: response.headers.get("set-cookie")?.split(";")[0] }
      })
    } finally {
      db.close()
    }
  } finally {
    await stop()
  }
}

async function verify() {
  let student, submit
  await runServer(true, async (db, send) => {
    const create = role => send("/api/akun", { Register: {
      name: "Penguji " + role, role, login: randomUUID() + "@example.org", password: "Uji!" + randomUUID(),
    } })
    const teacher = (await create("Guru")).cookie
    const room = (await send("/api/aksi", { Create: { name: "Kelas uji" } }, teacher)).id
    student = (await create("Siswa")).cookie
    const { code } = db.prepare("SELECT code FROM classrooms WHERE id=?").get(room)
    await send("/api/aksi", { Join: { code } }, student)
    const action = edit => ({ Class: { class: room, action: edit } })
    const { id } = await send("/api/aksi", action({ SaveTask: { task: { title: "Tugas awal", points: 100 }, mode: "Publish" } }), teacher)
    const upload = name => {
      const data = new FormData()
      data.append("file", new Blob(["Jawaban sebelum migrasi."]), name)
      return data
    }
    await send("/api/jawaban/" + room + "/" + id, upload("jawaban.py"), student, 503)
    assert.equal(db.prepare("SELECT count(*) n FROM files").get().n, 0)
    assert.deepEqual(readdirSync(resolve(data, "files")), [])
    const old = await send("/api/unggah/" + room, upload("lama.txt"), student)
    submit = action({ Submit: { id, mode: "Submit", files: [old] } })
    // A receipt from general classroom uploads cannot be used for new answers.
    await send("/api/aksi", submit, student, 400)
    const learner = db.prepare("SELECT id FROM users WHERE role='Siswa'").get().id
    db.prepare("INSERT INTO work(classroom,task,student,payload) VALUES(?,?,?,?)")
      .run(room, id, learner, JSON.stringify({ files: [old] }))
    await send("/api/aksi", submit, student, 503)
    assert.equal(db.prepare("SELECT count(*) n FROM answer_scans").get().n, 0)
    assert.equal(readdirSync(data).filter(p => /^\.(scan|upload)-/.test(p)).length, 0)
    console.log("OK · Pemindai tidak tersedia, tidak ada unggahan baru atau penyerahan yang diterima.")
  })
  await runServer(false, async (db, send) => {
    await send("/api/aksi", submit, student)
    assert.equal(db.prepare("SELECT count(*) n FROM answer_scans a JOIN files f ON f.key=a.file_key AND a.digest=f.digest").get().n, 1)
    assert.equal(JSON.parse(db.prepare("SELECT payload FROM work").get().payload).versions.length, 1)
    assert.equal(readdirSync(data).filter(p => /^\.(scan|upload)-/.test(p)).length, 0)
    console.log("OK · Setelah pemindaian berhasil, draf lama bisa diserahkan tanpa unggah ulang.")
  })
}
verify().finally(build.dispose).catch(error => { console.error(error); process.exitCode = 1 })
