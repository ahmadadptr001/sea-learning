use super::*;
use argon2::{
    password_hash::{rand_core::OsRng, SaltString},
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
};
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
};
use totp_rs::{Algorithm, Secret, TOTP};

const MONTH: i64 = 30 * 24 * 3600;
const SHORT_SESSION: i64 = 12 * 3600;

pub(super) fn read_preferences(con: &Connection, user: Id) -> Result<Preferences> {
    let raw: String = con.query_row("SELECT prefs FROM users WHERE id=?", [user], |r| r.get(0))?;
    parse(&raw)
}

fn save_preferences(con: &Connection, user: Id, prefs: &Preferences) -> Result<()> {
    con.execute(
        "UPDATE users SET prefs=? WHERE id=?",
        params![json(prefs)?, user],
    )?;
    Ok(())
}

pub(super) fn save_sidebar(con: &Connection, user: Id, ids: Vec<Id>) -> Result<()> {
    use std::collections::HashSet;
    let mut query = con.prepare(
        "SELECT classroom FROM members JOIN classrooms ON classroom=classrooms.id
        WHERE user_id=? AND (archived=0 OR json_extract(info,'$.show_archive')=1)",
    )?;
    let mut visible = query
        .query_map([user], |r| r.get::<_, Id>(0))?
        .collect::<rusqlite::Result<HashSet<_>>>()?;
    if ids.len() != visible.len() || !ids.iter().all(|id| visible.remove(id)) {
        return Err(Problem::conflict());
    }
    let mut prefs = read_preferences(con, user)?;
    prefs.sidebar_order = ids;
    save_preferences(con, user, &prefs)
}

fn remember(input: &Account) -> bool {
    !matches!(
        input,
        Account::Login {
            remember: false,
            ..
        }
    )
}
const FAILED: &str = "Email, nomor telepon, atau kata sandi tidak cocok.";
fn password_hash(password: &str) -> Result<String> {
    ensure(
        (8..=128).contains(&password.chars().count()),
        "Gunakan 8–128 karakter untuk kata sandi.",
    )?;
    Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|v| v.to_string())
        .map_err(Problem::system)
}
fn verify(password: &str, encoded: &str) -> Result<()> {
    let verified = password.len() <= 512
        && PasswordHash::new(encoded).is_ok_and(|p| {
            Argon2::default()
                .verify_password(password.as_bytes(), &p)
                .is_ok()
        });
    ensure(verified, FAILED)
}

pub fn login_name(input: &str) -> Result<String> {
    let login = input.trim().to_lowercase();
    let email =
        login.len() <= 254 && login.contains('@') && login.parse::<lettre::Address>().is_ok();
    let phone = login.trim_start_matches('+');
    let ok_phone = (8..=15).contains(&phone.len())
        && login.matches('+').count() <= 1
        && phone.bytes().all(|v| v.is_ascii_digit());
    ensure(
        email || ok_phone,
        "Masukkan email atau nomor telepon yang valid.",
    )?;
    Ok(login)
}
fn verify_otp(login: &str, encoded: String, otp: &str) -> Result<()> {
    ensure(
        !encoded.is_empty(),
        "Aktifkan verifikasi dua langkah terlebih dahulu.",
    )?;
    let key = Secret::Encoded(encoded)
        .to_bytes()
        .map_err(Problem::system)?;
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        key,
        Some("Sea Learning".into()),
        login.to_owned(),
    )
    .map_err(Problem::system)?;
    ensure(
        totp.check_current(otp.trim()).unwrap_or(false),
        "Kode verifikasi tidak valid atau kedaluwarsa.",
    )
}

type Attempts = HashMap<String, (i64, u32)>;
static FAILURES: LazyLock<Mutex<Attempts>> = LazyLock::new(Default::default);
fn limit(key: &str, success: Option<bool>) -> Result<()> {
    let mut map = FAILURES.lock().map_err(Problem::system)?;
    map.retain(|_, (t, _)| *t > now() - 300);
    if success == Some(true) {
        map.remove(&hash(key));
        return Ok(());
    }
    let (_, n) = map.entry(hash(key)).or_insert((now(), 0));
    if success == Some(false) {
        *n += 1;
    }
    if *n > 10 {
        return Err(Problem(
            StatusCode::TOO_MANY_REQUESTS,
            "Terlalu banyak percobaan. Coba lagi dalam 5 menit.".into(),
        ));
    }
    Ok(())
}

pub async fn handle(
    State(db): State<Database>,
    headers: HeaderMap,
    Json(input): Json<Account>,
) -> Result<Response> {
    let key = cookie(&headers);
    let persistent = remember(&input);
    let agent: String = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Browser")
        .chars()
        .take(240)
        .collect();
    let (data, session) = db
        .run(move |con| {
            let attempt = match &input {
                Account::Login { login, .. } | Account::Recover { login, .. } => {
                    Some(login.trim().to_lowercase())
                }
                Account::ChangePassword { .. }
                | Account::ConfirmMfa { .. }
                | Account::SetupMfa { .. }
                | Account::DisableMfa { .. } => Some(key.clone()),
                _ => None,
            };
            if let Some(k) = &attempt {
                limit(k, None)?;
            }
            let result = process(con, input, &key, &agent);
            if let Some(k) = &attempt {
                // A valid first factor is not a successful two-factor sign-in.
                let challenge = matches!(&result,Ok((data,None)) if data.value=="otp");
                if !challenge {
                    limit(k, Some(result.is_ok()))?;
                }
            }
            result
        })
        .await?;
    let mut response = Json(data).into_response();
    if let Some(session) = session {
        let age = if session.is_empty() {
            "; Max-Age=0".to_owned()
        } else if persistent {
            format!("; Max-Age={MONTH}")
        } else {
            String::new()
        };
        let secure = if std::env::var("LUMINA_SECURE_COOKIE").as_deref() == Ok("1") {
            "; Secure"
        } else {
            ""
        };
        let value = format!("lumina={session}; HttpOnly; Path=/{age}; SameSite=Lax{secure}");
        response.headers_mut().insert(
            header::SET_COOKIE,
            HeaderValue::from_str(&value).map_err(Problem::system)?,
        );
    }
    Ok(response)
}

fn process(
    con: &mut Connection,
    input: Account,
    key: &str,
    agent: &str,
) -> Result<(ResponseData, Option<String>)> {
    use Account::*;
    let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let ttl = if remember(&input) {
        MONTH
    } else {
        SHORT_SESSION
    };
    let mut issue = None;
    let mut clear = false;
    let mut reply = ResponseData::message("Perubahan disimpan");
    match input {
        Register {
            name,
            login,
            password,
            role,
        } => {
            let login = login_name(&login)?;
            let name = required(&name, 90)?;
            ensure(
                !tx.exists("SELECT 1 FROM users WHERE login=? AND demo=0", [&login])?,
                "Akun sudah terdaftar. Silakan masuk.",
            )?;
            let recovery = token()[..24].to_string();
            tx.execute(
                "INSERT INTO users(name,login,role,password,recovery,changed) VALUES(?,?,?,?,?,?)",
                params![
                    name,
                    login,
                    format!("{role:?}"),
                    password_hash(&password)?,
                    hash(&recovery),
                    now()
                ],
            )?;
            issue = Some(tx.last_insert_rowid());
            reply = ResponseData::value(recovery, "Akun berhasil dibuat");
        }
        Login {
            login,
            password,
            otp,
            ..
        } => {
            let login = login_name(&login)?;
            let (p, passwd, mfa): (Person, String, String) = tx
                .query_row(
                    "SELECT * FROM users WHERE login=? AND demo=0",
                    [&login],
                    |r| Ok((db::person(r)?, r.get("password")?, r.get("mfa")?)),
                )
                .optional()?
                .ok_or_else(|| Problem::invalid(FAILED))?;
            verify(&password, &passwd)?;
            if !mfa.is_empty() {
                if otp.is_empty() {
                    return Ok((ResponseData::value("otp", "Masukkan kode verifikasi"), None));
                }
                verify_otp(&login, mfa, &otp)?;
            }
            issue = Some(p.id);
        }
        Demo { role } => {
            allow(demo::enabled())?;
            let login = if role == Role::Guru {
                "ratna@sekolah.id"
            } else {
                "rani@sekolah.id"
            };
            issue = Some(tx.query_row(
                "SELECT id FROM users WHERE demo=1 AND login=?",
                [login],
                |r| r.get(0),
            )?);
        }
        Recover {
            login,
            code,
            password,
        } => {
            let login = login_name(&login)?;
            let id: Id = tx
                .query_row(
                    "SELECT id FROM users WHERE demo=0 AND login=? AND recovery=?",
                    params![login, hash(code.trim())],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or_else(|| Problem::invalid("Identitas atau kode pemulihan tidak cocok."))?;
            let recovery = token()[..24].to_string();
            tx.execute("UPDATE users SET password=?, recovery=?, mfa='',pending_mfa='',changed=? WHERE id=?",
                params![password_hash(&password)?,hash(&recovery),now(),id])?;
            tx.execute("DELETE FROM sessions WHERE user_id=?", [id])?;
            issue = Some(id);
            reply = ResponseData::value(recovery, "Kata sandi diganti");
        }
        Logout => {
            clear = true;
        }
        other => {
            let me = db::user(&tx, key)?;
            let (passwd, mfa, pending): (String, String, String) = tx.query_row(
                "SELECT password,mfa,pending_mfa FROM users WHERE id=?",
                [me.id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            let real = || ensure(!me.demo, "Pengamanan akun tidak bisa diubah dalam demo.");
            match other {
                Preferences(mut prefs) => {
                    ensure((7..=9).contains(&prefs.zone), "Zona waktu tidak valid.")?;
                    prefs.sidebar_order = read_preferences(&tx, me.id)?.sidebar_order;
                    save_preferences(&tx, me.id, &prefs)?;
                }
                DarkMode(dark) => {
                    let mut prefs = read_preferences(&tx, me.id)?;
                    prefs.dark = dark;
                    save_preferences(&tx, me.id, &prefs)?;
                }
                SidebarOrder(ids) => {
                    save_sidebar(&tx, me.id, ids)?;
                    reply.message = "Urutan kelas disimpan".into();
                }
                Profile { name, photo } => {
                    if !photo.is_empty() {
                        allow(tx.exists(
                            "SELECT 1 FROM files WHERE owner=? AND key=? AND classroom IS NULL",
                            params![me.id, photo],
                        )?)?;
                    }
                    tx.execute(
                        "UPDATE users SET name=?,photo=? WHERE id=?",
                        params![required(&name, 90)?, photo, me.id],
                    )?;
                }
                ChangePassword { old, new } => {
                    real()?;
                    verify(&old, &passwd)?;
                    tx.execute(
                        "UPDATE users SET password=?,changed=? WHERE id=?",
                        params![password_hash(&new)?, now(), me.id],
                    )?;
                    tx.execute(
                        "DELETE FROM sessions WHERE user_id=? AND token<>?",
                        params![me.id, key],
                    )?;
                    reply.message = "Kata sandi diganti. Perangkat lain telah keluar.".into();
                }
                SetupMfa { password } => {
                    real()?;
                    verify(&password, &passwd)?;
                    allow(mfa.is_empty())?;
                    let secret = Secret::generate_secret().to_encoded().to_string();
                    tx.execute(
                        "UPDATE users SET pending_mfa=? WHERE id=?",
                        params![secret, me.id],
                    )?;
                    reply.value = secret;
                }
                ConfirmMfa { otp } => {
                    real()?;
                    allow(mfa.is_empty())?;
                    verify_otp(&me.login, pending, &otp)?;
                    tx.execute(
                        "UPDATE users SET mfa=pending_mfa,pending_mfa='' WHERE id=?",
                        [me.id],
                    )?;
                    tx.execute(
                        "DELETE FROM sessions WHERE user_id=? AND token<>?",
                        params![me.id, key],
                    )?;
                }
                DisableMfa { password, otp } => {
                    real()?;
                    verify(&password, &passwd)?;
                    verify_otp(&me.login, mfa, &otp)?;
                    tx.execute("UPDATE users SET mfa='',pending_mfa='' WHERE id=?", [me.id])?;
                }
                Revoke { session } => {
                    real()?;
                    if session == 0 {
                        tx.execute("DELETE FROM sessions WHERE user_id=?", [me.id])?;
                        clear = true;
                    } else {
                        tx.execute(
                            "DELETE FROM sessions WHERE id=? AND user_id=?",
                            [session, me.id],
                        )?;
                        clear = !tx.exists("SELECT 1 FROM sessions WHERE token=?", [key])?;
                    }
                }
                Read { notice } => {
                    tx.execute(
                        "UPDATE notices SET seen=1 WHERE user_id=?1 AND (?2=0 OR id=?2)",
                        [me.id, notice],
                    )?;
                    reply.message.clear();
                }
                _ => unreachable!(),
            }
        }
    }
    if clear || issue.is_some() {
        tx.execute("DELETE FROM sessions WHERE token=?", [key])?;
    }
    let session = if let Some(id) = issue {
        reply.role = Some(
            tx.query_row("SELECT * FROM users WHERE id=?", [id], db::person)?
                .role,
        );
        let value = token();
        tx.execute(
            "INSERT INTO sessions (token,user_id,agent,created,expires) VALUES(?,?,?,?,?)",
            params![hash(&value), id, agent, now(), now() + ttl],
        )?;
        Some(value)
    } else if clear {
        Some(String::new())
    } else {
        None
    };
    tx.commit()?;
    Ok((reply, session))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_survives_reopening_but_expires_and_can_be_revoked() -> Result<()> {
        let mut con = Connection::open_in_memory()?;
        con.execute_batch(include_str!("schema.sql"))?;
        let email = "salma@example.org";
        let password = "Sandi.Contoh-826";
        let (registration, first) = process(
            &mut con,
            Account::Register {
                login: email.into(),
                name: "Salma".into(),
                role: Role::Siswa,
                password: password.into(),
            },
            "",
            "Browser A",
        )?;
        let first = first.unwrap();
        let key = hash(&first);
        assert_eq!(registration.role, Some(Role::Siswa));
        assert!(db::user(&con, &first).is_err());
        let me = db::user(&con, &key)?;
        let initial = db::workspace(&con, me, &key)?;
        assert!(initial.classes.is_empty());
        assert!(initial.devices[0].current);
        assert_eq!(initial.devices[0].expires - initial.devices[0].since, MONTH);
        assert!(!json(&initial)?.contains(password));
        let login = |remember| Account::Login {
            login: email.into(),
            password: password.into(),
            otp: String::new(),
            remember,
        };
        let (response, second) = process(&mut con, login(false), "", "Browser B")?;
        let second = hash(&second.unwrap());
        assert_eq!(response.role, Some(Role::Siswa));
        let snapshot = db::workspace(&con, db::user(&con, &second)?, &second)?;
        let current = snapshot.devices.iter().find(|d| d.current).unwrap();
        assert_eq!(snapshot.devices.len(), 2);
        assert_eq!(current.expires - current.since, SHORT_SESSION);
        let other = snapshot.devices.iter().find(|d| !d.current).unwrap();
        process(
            &mut con,
            Account::Revoke { session: other.id },
            &second,
            "Browser B",
        )?;
        assert!(db::user(&con, &key).is_err());
        assert!(db::user(&con, &second).is_ok());
        con.execute("UPDATE sessions SET expires=?", [now()])?;
        assert!(db::user(&con, &second).is_err());
        let (_, session) = process(&mut con, login(true), "", "Browser C")?;
        let third = hash(&session.unwrap());
        let (_, clear) = process(&mut con, Account::Logout, &third, "Browser C")?;
        assert_eq!(clear.as_deref(), Some(""));
        assert!(db::user(&con, &third).is_err());
        Ok(())
    }

    #[test]
    fn recovery_rotates_the_code_and_closes_old_sessions() -> Result<()> {
        let mut con = Connection::open_in_memory()?;
        con.execute_batch(include_str!("schema.sql"))?;
        let login = "+628112222333";
        let (registration, old) = process(
            &mut con,
            Account::Register {
                login: login.into(),
                name: "Nila".into(),
                role: Role::Guru,
                password: "Kata-sandi-lama10".into(),
            },
            "",
            "Perangkat",
        )?;
        let recover = || Account::Recover {
            login: login.into(),
            code: registration.value.clone(),
            password: "Kata-sandi-baru20".into(),
        };
        let (renewed, new) = process(&mut con, recover(), "", "Perangkat")?;
        assert_ne!(registration.value, renewed.value);
        assert!(db::user(&con, &hash(&old.unwrap())).is_err());
        assert_eq!(db::user(&con, &hash(&new.unwrap()))?.role, Role::Guru);
        assert!(process(&mut con, recover(), "", "Perangkat").is_err());
        Ok(())
    }
}
