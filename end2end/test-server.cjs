// Keep Playwright independent of cargo-leptos watch. A rebuild can replace
// target/site during a test, and Windows locks a running executable.
const { constants, copyFileSync, cpSync, mkdirSync, mkdtempDisposableSync, mkdtempSync, realpathSync, statSync } = require("node:fs")
const { dirname, resolve } = require("node:path")
const { spawn } = require("node:child_process")
const { setTimeout: delay } = require("node:timers/promises")
const root = resolve(__dirname, "..")
const sourceSite = process.env.SEA_TEST_SITE || resolve(root, "target/site")

function snapshot() {
  const windows = process.platform === "win32"
  const folder = resolve(realpathSync(root), "target/e2e")
  mkdirSync(folder, { recursive: true })
  const prefix = resolve(folder, "suite-")
  const temp = mkdtempDisposableSync?.(prefix)
  const run = temp?.path ?? mkdtempSync(prefix)
  // Only release a directory created by this process. Never sweep prior runs.
  const dispose = () => {
    if (temp && dirname(run) === folder && realpathSync(run) === run) temp.remove()
  }
  try {
    const exe = resolve(run, windows ? "classroom-test.exe" : "classroom-test")
    const site = resolve(run, "site")
    const source = resolve(root, windows ? "target/debug/sea-learning.exe" : "target/debug/sea-learning")
    copyFileSync(process.env.SEA_TEST_BIN || source, exe, constants.COPYFILE_EXCL)
    cpSync(sourceSite, site, { recursive: true })
    return { exe, site, data: resolve(run, "data"), dispose }
  } catch (error) {
    dispose()
    throw error
  }
}

// cargo-leptos temporarily removes pkg while compiling the next browser bundle.
// Don't start all three browsers with a copy containing only the stylesheet.
function complete(site) {
  return ["browser.js", "document-viewer.js", "agenda-folder.js", "calendar-pocket.svg", "reorder.js", "paper.js",
    "class-flow.js", "ekosistem.svg", "cta-laser.js", "vendor/react-bits/laser-flow.js", "user-cursor.js",
    "pkg/sea-learning.css", "pkg/sea-learning.js", "pkg/sea-learning.wasm"]
    .every(file => statSync(resolve(site, file), { throwIfNoEntry: false })?.size > 0)
}

async function browserSnapshot() {
  const deadline = Date.now() + 90_000
  do {
    if (complete(sourceSite)) {
      try {
        const build = snapshot()
        if (complete(build.site)) return build
        build.dispose()
      } catch (error) {
        if (error.code !== "ENOENT") throw error
      }
    }
    await delay(500)
  } while (Date.now() < deadline)
  throw new Error("Build server dan situs belum lengkap. Jalankan cargo leptos build sebelum menguji.")
}

async function start({ exe, site, data }, baseURL, { demo = false, unavailable = false } = {}) {
  const { host, hostname } = new URL(baseURL)
  if (hostname !== "127.0.0.1") throw new Error("Server uji hanya dapat dijalankan di localhost.")
  const env = {
    ...process.env, LEPTOS_ENV: "PROD", LEPTOS_SITE_ADDR: host, LEPTOS_SITE_ROOT: site,
    LEPTOS_OUTPUT_NAME: "sea-learning", LUMINA_DATA_DIR: data, LUMINA_BASE_URL: baseURL,
    LUMINA_DEMO: demo ? "1" : "0", LUMINA_SECURE_COOKIE: "0",
    LUMINA_SMTP_HOST: "", LUMINA_SMTP_FROM: "",
  }
  if (unavailable) env.LUMINA_CLAMSCAN = resolve(data, "no-scanner")
  const child = spawn(exe, {
    cwd: root, windowsHide: true, stdio: ["ignore", "pipe", "inherit"], env,
  })
  const done = new Promise(resolve => child.once("close", resolve))
  const stop = async () => {
    if (child.pid && child.exitCode === null && !child.signalCode) child.kill()
    await done
  }
  let timer
  try {
    // main.rs prints to stdout only after binding the requested port.
    await new Promise((ready, reject) => {
      timer = setTimeout(() => reject(new Error("Server uji belum siap setelah 30 detik.")), 30_000)
      child.once("error", reject)
      child.once("close", () => reject(new Error("Server uji berhenti saat dimulai.")))
      child.stdout.once("data", ready)
    })
    return stop
  } catch (error) {
    await stop()
    throw error
  } finally {
    clearTimeout(timer)
  }
}

// Playwright's global teardown waits for SQLite and the Windows executable
// to be released before disposing of this run's local copy.
module.exports = async function setup(config) {
  const build = await browserSnapshot()
  try {
    const stop = await start(build, config.projects[0].use.baseURL, { demo: true })
    return async () => {
      await stop()
      build.dispose()
    }
  } catch (error) {
    build.dispose()
    throw error
  }
}
module.exports.snapshot = snapshot
module.exports.start = start
